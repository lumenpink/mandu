//! Spec #65 (#67): referências sobre a casca — listagem de storage e
//! coleta de notas de referência sem vault local.

use mandu_core::refs::{load_reference_notes_from_storage, ReferenceIndex};
use mandu_core::shell::{MemoryStorage, Storage};
use std::path::{Path, PathBuf};

const REF_A: &str = "---\ntype: reference\ncitekey: silva2024\nzotero_key: ABCD1234\ntitle: Educação popular\nauthors:\n  - family: Silva\n    given: João\nyear: 2024\nitem_type: book\n---\n\n# Educação popular\n";
const REF_B: &str = "---\ntype: reference\ncitekey: santos2023\nzotero_key: EFGH5678\ntitle: Algoritmos\nyear: 2023\nitem_type: book\n---\n\n# Algoritmos\n";

fn memory_with_refs() -> MemoryStorage {
    let storage = MemoryStorage::new();
    storage
        .write(Path::new("refs/silva2024.md"), REF_A.as_bytes())
        .unwrap();
    storage
        .write(Path::new("refs/sub/santos2023.md"), REF_B.as_bytes())
        .unwrap();
    storage
        .write(Path::new("notas/comum.md"), b"# comum\n")
        .unwrap();
    storage
        .write(Path::new("refs/rascunho.txt"), b"nao e md\n")
        .unwrap();
    storage
}

#[test]
fn listagem_memoria_distingue_arquivo_e_diretorio() {
    let storage = memory_with_refs();
    let mut entries = storage.list(Path::new("refs")).expect("lista refs");
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    let paths: Vec<(PathBuf, bool)> = entries.iter().map(|e| (e.path.clone(), e.is_dir)).collect();
    assert_eq!(
        paths,
        vec![
            (PathBuf::from("refs/rascunho.txt"), false),
            (PathBuf::from("refs/silva2024.md"), false),
            (PathBuf::from("refs/sub"), true),
        ]
    );
}

#[test]
fn coleta_recursiva_sobre_a_casca_e_indice_resolve() {
    let storage = memory_with_refs();
    let (notes, errors) = load_reference_notes_from_storage(&storage, &["refs".to_string()]);
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(notes.len(), 2, "só os .md sob refs/, recursivo");

    let index = ReferenceIndex::from_notes(&notes);
    assert!(index.diagnostics.is_empty());
    assert_eq!(
        index.resolve("silva2024").map(|r| r.title.as_str()),
        Some("Educação popular")
    );
    assert!(index.resolve("santos2023").is_some());
}

#[test]
fn coleta_diretorio_ausente_e_erro_reportado() {
    let storage = memory_with_refs();
    let (notes, errors) = load_reference_notes_from_storage(&storage, &["inexistente".to_string()]);
    assert!(notes.is_empty());
    assert_eq!(errors.len(), 1);
    assert!(errors[0].contains("inexistente"));
}
