//! Contrato da casca de editores (#55) e regra de conflito por hash (#56).
//!
//! Estes testes nasceram antes da implementação: na `main` anterior eles
//! falham porque `mandu_core::shell` ainda não existe.

use mandu_core::shell::{
    conflict_path_for, sha256_hex, Document, DocumentEditor, DocumentMeta, EditorDescriptor,
    EditorError, EditorRegistry, EditorShell, LocalStorage, MemoryStorage, SaveOutcome, ShellError,
    Storage,
};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::tempdir;

const MARKDOWN: EditorDescriptor = EditorDescriptor {
    id: "markdown",
    extensions: &["md", "markdown", "txt"],
    mime_types: &["text/markdown", "text/plain"],
};

fn shell_memory() -> EditorShell<MemoryStorage> {
    let mut shell = EditorShell::new(MemoryStorage::new());
    shell.register_editor(MARKDOWN);
    shell
}

/// Editor mínimo de teste: prova que o contrato recebe e devolve bytes sem
/// tocar em disco nem em storage.
struct EchoEditor {
    meta: Option<DocumentMeta>,
    bytes: Vec<u8>,
}

impl DocumentEditor for EchoEditor {
    fn descriptor(&self) -> EditorDescriptor {
        MARKDOWN
    }

    fn load(&mut self, document: Document) -> Result<(), EditorError> {
        self.meta = Some(document.meta);
        self.bytes = document.bytes;
        Ok(())
    }

    fn content_bytes(&self) -> Vec<u8> {
        self.bytes.clone()
    }

    fn meta(&self) -> Option<&DocumentMeta> {
        self.meta.as_ref()
    }
}

#[test]
fn test_meta_from_path_derives_name_and_mime() {
    let meta = DocumentMeta::from_path(Path::new("/cofre/nota.md"));
    assert_eq!(meta.name, "nota.md");
    assert_eq!(meta.mime, "text/markdown");

    let meta = DocumentMeta::from_path(Path::new("planilha.xlsx"));
    assert_eq!(
        meta.mime,
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
    );

    let meta = DocumentMeta::from_path(Path::new("binario.xyz"));
    assert_eq!(meta.mime, "application/octet-stream");
}

#[test]
fn test_registry_resolves_editor_by_extension_and_mime() {
    let mut registry = EditorRegistry::new();
    registry.register(MARKDOWN);

    let by_extension = DocumentMeta {
        name: "nota.md".to_string(),
        mime: "application/octet-stream".to_string(),
    };
    assert_eq!(registry.find(&by_extension).map(|d| d.id), Some("markdown"));

    let by_mime = DocumentMeta {
        name: "sem-extensao".to_string(),
        mime: "text/markdown".to_string(),
    };
    assert_eq!(registry.find(&by_mime).map(|d| d.id), Some("markdown"));

    let unsupported = DocumentMeta::from_path(Path::new("planilha.xlsx"));
    assert!(registry.find(&unsupported).is_none());
}

#[test]
fn test_sha256_hex_matches_known_vector() {
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn test_conflict_path_naming() {
    assert_eq!(
        conflict_path_for(Path::new("/cofre/nota.md"), "20261212-1600"),
        PathBuf::from("/cofre/nota.conflito-20261212-1600.md")
    );
    assert_eq!(
        conflict_path_for(Path::new("/cofre/nota.tar.md"), "20261212-1600"),
        PathBuf::from("/cofre/nota.tar.conflito-20261212-1600.md")
    );
    assert_eq!(
        conflict_path_for(Path::new("/cofre/sem-extensao"), "20261212-1600"),
        PathBuf::from("/cofre/sem-extensao.conflito-20261212-1600")
    );
}

#[test]
fn test_open_save_roundtrip_through_memory_storage_and_editor_contract() {
    let shell = shell_memory();
    let path = Path::new("nota.md");
    shell.storage().write(path, b"conteudo base").expect("seed");

    let (document, mut session) = shell.open(path).expect("open");
    assert_eq!(document.meta.name, "nota.md");
    assert_eq!(document.meta.mime, "text/markdown");
    assert_eq!(
        session.base_hash(),
        Some(sha256_hex(b"conteudo base").as_str())
    );

    let mut editor = EchoEditor {
        meta: None,
        bytes: Vec::new(),
    };
    editor.load(document).expect("editor load");
    assert_eq!(editor.meta().map(|m| m.name.as_str()), Some("nota.md"));
    editor.bytes = b"conteudo editado".to_vec();

    let outcome = shell
        .save(&mut session, &editor.content_bytes())
        .expect("save");
    assert_eq!(
        outcome,
        SaveOutcome::Saved {
            path: PathBuf::from("nota.md")
        }
    );
    assert_eq!(
        shell.storage().read(path).expect("read back"),
        b"conteudo editado"
    );
    // Base atualizado: segundo salvamento não pode dar falso conflito.
    assert_eq!(
        session.base_hash(),
        Some(sha256_hex(b"conteudo editado").as_str())
    );
    let outcome = shell.save(&mut session, b"segunda edicao").expect("save 2");
    assert!(matches!(outcome, SaveOutcome::Saved { .. }));
    assert_eq!(
        shell.storage().read(path).expect("read back 2"),
        b"segunda edicao"
    );
}

#[test]
fn test_open_refuses_file_without_registered_editor() {
    let shell = shell_memory();
    let path = Path::new("planilha.xlsx");
    shell.storage().write(path, b"PK\x03\x04").expect("seed");

    let result = shell.open(path);
    assert!(
        matches!(result, Err(ShellError::UnsupportedEditor { .. })),
        "arquivo sem editor registrado deve ser recusado pela casca"
    );
}

#[test]
fn test_external_change_generates_conflict_copy_without_overwriting() {
    let shell = shell_memory();
    let path = Path::new("nota.md");
    shell.storage().write(path, b"base").expect("seed");
    let (_document, mut session) = shell.open(path).expect("open");

    // Mudança externa (Syncthing, outra instância, a Blau) depois da abertura.
    shell
        .storage()
        .write(path, b"versao externa")
        .expect("external");

    let outcome = shell
        .save_at(&mut session, b"minha edicao", "20261212-1600")
        .expect("save");
    let conflict_path = PathBuf::from("nota.conflito-20261212-1600.md");
    assert_eq!(
        outcome,
        SaveOutcome::Conflict {
            path: PathBuf::from("nota.md"),
            conflict_path: conflict_path.clone(),
        }
    );
    assert_eq!(
        shell.storage().read(path).expect("original"),
        b"versao externa",
        "destino externo nunca é sobrescrito"
    );
    assert_eq!(
        shell.storage().read(&conflict_path).expect("copia"),
        b"minha edicao"
    );
    // Base não anda no conflito: salvar de novo continua protegendo o destino
    // e gera outra cópia, sem sobrescrever a primeira.
    assert_eq!(session.base_hash(), Some(sha256_hex(b"base").as_str()));
    let outcome = shell
        .save_at(&mut session, b"minha edicao 2", "20261212-1600")
        .expect("save 2");
    assert_eq!(
        outcome,
        SaveOutcome::Conflict {
            path: PathBuf::from("nota.md"),
            conflict_path: PathBuf::from("nota.conflito-20261212-1600-2.md"),
        }
    );
    assert_eq!(
        shell
            .storage()
            .read(&conflict_path)
            .expect("copia 1 intacta"),
        b"minha edicao"
    );
}

#[test]
fn test_external_deletion_generates_conflict_copy() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("nota.md");
    fs::write(&path, "base").expect("seed");

    let mut shell = EditorShell::new(LocalStorage);
    shell.register_editor(MARKDOWN);
    let (_document, mut session) = shell.open(&path).expect("open");

    fs::remove_file(&path).expect("external delete");

    let outcome = shell
        .save_at(&mut session, b"minha edicao", "20261212-1600")
        .expect("save");
    assert!(matches!(outcome, SaveOutcome::Conflict { .. }));
    assert!(!path.exists(), "remoção externa é respeitada");
    let conflict = dir.path().join("nota.conflito-20261212-1600.md");
    assert_eq!(fs::read(&conflict).expect("copia"), b"minha edicao");
}

#[test]
fn test_external_creation_where_new_file_was_expected_generates_conflict() {
    let shell = shell_memory();
    let path = Path::new("nova_nota.md");
    let mut session = shell.open_new(path);
    assert_eq!(session.base_hash(), None);

    shell
        .storage()
        .write(path, b"criada por fora")
        .expect("external create");

    let outcome = shell
        .save_at(&mut session, b"meu rascunho", "20261212-1600")
        .expect("save");
    assert!(matches!(outcome, SaveOutcome::Conflict { .. }));
    assert_eq!(
        shell.storage().read(path).expect("original"),
        b"criada por fora"
    );
}

#[test]
fn test_new_file_save_creates_destination() {
    let shell = shell_memory();
    let path = Path::new("nova_nota.md");
    let mut session = shell.open_new(path);

    let outcome = shell.save(&mut session, b"primeiro texto").expect("save");
    assert!(matches!(outcome, SaveOutcome::Saved { .. }));
    assert_eq!(shell.storage().read(path).expect("read"), b"primeiro texto");
    assert_eq!(
        session.base_hash(),
        Some(sha256_hex(b"primeiro texto").as_str())
    );
}

#[test]
fn test_identical_external_content_is_saved_without_conflict_copy() {
    let shell = shell_memory();
    let path = Path::new("nota.md");
    shell.storage().write(path, b"base").expect("seed");
    let (_document, mut session) = shell.open(path).expect("open");

    shell
        .storage()
        .write(path, b"mesmo texto")
        .expect("external");

    let outcome = shell
        .save_at(&mut session, b"mesmo texto", "20261212-1600")
        .expect("save");
    assert!(matches!(outcome, SaveOutcome::Saved { .. }));
    assert!(
        !shell
            .storage()
            .exists(Path::new("nota.conflito-20261212-1600.md")),
        "conteúdo idêntico não gera cópia de conflito"
    );
}

#[test]
fn test_save_as_explicit_destination_overwrites_chosen_file() {
    let shell = shell_memory();
    let origin = Path::new("nota.md");
    let target = Path::new("escolhida.md");
    shell.storage().write(origin, b"base").expect("seed origin");
    shell
        .storage()
        .write(target, b"conteudo anterior do destino")
        .expect("seed target");
    let (_document, mut session) = shell.open(origin).expect("open");

    // Salvar Como é escolha explícita da usuária: grava no destino escolhido.
    let outcome = shell
        .save_as(&mut session, target, b"texto salvo como")
        .expect("save_as");
    assert_eq!(
        outcome,
        SaveOutcome::Saved {
            path: PathBuf::from("escolhida.md")
        }
    );
    assert_eq!(session.path(), target);
    assert_eq!(
        shell.storage().read(target).expect("target"),
        b"texto salvo como"
    );
    assert_eq!(shell.storage().read(origin).expect("origin"), b"base");
}
