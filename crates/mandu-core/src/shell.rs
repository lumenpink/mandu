//! Casca mínima de editores (#55) e regra de conflito por hash (#56).
//!
//! A casca é a única peça que fala com o armazenamento. Editores recebem
//! bytes + metadados mínimos ([`Document`]) e devolvem bytes; nenhum editor
//! toca disco nem, no futuro, o Mocambo diretamente (SPEC-002 seção 2,
//! ADR-004). Storage Mocambo/WebDAV é marco próprio (#57) e entra como outra
//! implementação de [`Storage`].
//!
//! Conflito: ao abrir, a casca guarda o SHA-256 do conteúdo base na
//! [`DocumentSession`]. Ao salvar, relê o destino; se o hash divergiu da
//! base, não sobrescreve — grava cópia de conflito ao lado
//! (`nome.conflito-AAAAMMDD-HHMM.ext`). Sem trava, sem merge.

use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Metadados mínimos de um documento entregue ao editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentMeta {
    pub name: String,
    pub mime: String,
}

impl DocumentMeta {
    /// Deriva nome e MIME do caminho, pela extensão.
    #[must_use]
    pub fn from_path(path: &Path) -> Self {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string_lossy().into_owned());
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let mime = match extension.as_str() {
            "md" | "markdown" => "text/markdown",
            "txt" => "text/plain",
            "csv" => "text/csv",
            "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            _ => "application/octet-stream",
        };
        Self {
            name,
            mime: mime.to_string(),
        }
    }

    /// Extensão do nome, em minúsculas, sem o ponto.
    #[must_use]
    pub fn extension(&self) -> Option<String> {
        Path::new(&self.name)
            .extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_ascii_lowercase)
    }
}

/// Documento como a casca o entrega ao editor: metadados + bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub meta: DocumentMeta,
    pub bytes: Vec<u8>,
}

/// Um item da listagem de um diretório do storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListEntry {
    pub path: PathBuf,
    pub is_dir: bool,
}

/// Armazenamento atrás da casca: local, em memória (testes) e Mocambo via
/// WebDAV (#57, feature `storage-mocambo`).
pub trait Storage {
    /// Lê os bytes do destino. `NotFound` significa "não existe".
    fn read(&self, path: &Path) -> io::Result<Vec<u8>>;
    /// Lista os filhos diretos de um diretório (arquivos e
    /// subdiretórios), para coleta sobre a casca (#67). A implementação
    /// padrão devolve `Unsupported`: storage que não sabe listar falha
    /// alto, nunca em silêncio.
    fn list(&self, _dir: &Path) -> io::Result<Vec<ListEntry>> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "este storage não sabe listar diretórios",
        ))
    }
    /// Grava os bytes no destino, substituindo o conteúdo anterior.
    ///
    /// Storage com escrita condicional (Mocambo/ETag) devolve
    /// `io::ErrorKind::AlreadyExists` quando o destino mudou entre a última
    /// leitura e esta escrita e **nada foi gravado**; a casca trata esse
    /// sinal como conflito e grava a cópia ao lado. Storage sem condição
    /// (local, memória) nunca produz esse kind.
    fn write(&self, path: &Path, bytes: &[u8]) -> io::Result<()>;
    /// Se o destino existe.
    fn exists(&self, path: &Path) -> bool;
}

/// Storage em sistema de arquivos local. Não cria diretórios pai: gravar em
/// diretório inexistente falha, como antes da casca.
#[derive(Debug, Clone, Copy, Default)]
pub struct LocalStorage;

impl Storage for LocalStorage {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        std::fs::read(path)
    }

    fn list(&self, dir: &Path) -> io::Result<Vec<ListEntry>> {
        let mut entries = Vec::new();
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let is_dir = entry.file_type().is_ok_and(|t| t.is_dir());
            entries.push(ListEntry {
                path: entry.path(),
                is_dir,
            });
        }
        entries.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(entries)
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        std::fs::write(path, bytes)
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }
}

/// Storage em memória, para testes e para provar que a casca não depende de
/// disco. Não é cache de produção.
#[derive(Debug, Default)]
pub struct MemoryStorage {
    files: RefCell<HashMap<PathBuf, Vec<u8>>>,
}

impl MemoryStorage {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl Storage for MemoryStorage {
    fn list(&self, dir: &Path) -> io::Result<Vec<ListEntry>> {
        let prefix = {
            let d = dir.to_string_lossy().trim_end_matches('/').to_string();
            if d.is_empty() || d == "." {
                String::new()
            } else {
                format!("{d}/")
            }
        };
        let mut entries: Vec<ListEntry> = Vec::new();
        for key in self.files.borrow().keys() {
            let key_str = key.to_string_lossy();
            let Some(rest) = key_str.strip_prefix(&prefix) else {
                continue;
            };
            if rest.is_empty() {
                continue;
            }
            let (first, is_dir) = match rest.split_once('/') {
                Some((head, _)) => (head.to_string(), true),
                None => (rest.to_string(), false),
            };
            let path = if prefix.is_empty() {
                PathBuf::from(&first)
            } else {
                PathBuf::from(format!("{prefix}{first}"))
            };
            let entry = ListEntry { path, is_dir };
            if !entries.contains(&entry) {
                entries.push(entry);
            }
        }
        entries.sort_by(|a, b| a.path.cmp(&b.path));
        if entries.is_empty() && !prefix.is_empty() {
            // Memória não representa diretório vazio: prefixo sem nenhum
            // arquivo é ausência, como no disco.
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("diretório não encontrado: {}", dir.display()),
            ));
        }
        Ok(entries)
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.files.borrow().get(path).cloned().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!("não encontrado: {}", path.display()),
            )
        })
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        self.files
            .borrow_mut()
            .insert(path.to_path_buf(), bytes.to_vec());
        Ok(())
    }

    fn exists(&self, path: &Path) -> bool {
        self.files.borrow().contains_key(path)
    }
}

/// Erro ao carregar um documento num editor.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum EditorError {
    #[error("documento não é UTF-8 válido")]
    InvalidUtf8,
    #[error("editor não aceita o documento {name} ({mime})")]
    Unsupported { name: String, mime: String },
}

/// Identidade e tipos aceitos por um editor registrado na casca.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EditorDescriptor {
    pub id: &'static str,
    pub extensions: &'static [&'static str],
    pub mime_types: &'static [&'static str],
}

impl EditorDescriptor {
    /// Aceita o documento por extensão do nome ou por MIME.
    #[must_use]
    pub fn accepts(&self, meta: &DocumentMeta) -> bool {
        let by_extension = meta
            .extension()
            .is_some_and(|ext| self.extensions.contains(&ext.as_str()));
        let by_mime = self.mime_types.contains(&meta.mime.as_str());
        by_extension || by_mime
    }
}

/// Contrato de editor: recebe bytes + metadados, devolve bytes. Editor
/// nenhum fala com storage.
pub trait DocumentEditor {
    fn descriptor(&self) -> EditorDescriptor;
    /// Carrega o documento. Em erro, o buffer anterior deve ficar intacto.
    fn load(&mut self, document: Document) -> Result<(), EditorError>;
    /// Bytes atuais do buffer, para a casca gravar.
    fn content_bytes(&self) -> Vec<u8>;
    /// Metadados do documento carregado, se houver.
    fn meta(&self) -> Option<&DocumentMeta>;
}

/// Registro de editores por extensão/MIME (ADR-004). Guarda descritores;
/// a construção do editor concreto é da interface que hospeda a casca.
#[derive(Debug, Clone, Default)]
pub struct EditorRegistry {
    descriptors: Vec<EditorDescriptor>,
}

impl EditorRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, descriptor: EditorDescriptor) {
        if !self.descriptors.iter().any(|d| d.id == descriptor.id) {
            self.descriptors.push(descriptor);
        }
    }

    #[must_use]
    pub fn find(&self, meta: &DocumentMeta) -> Option<&EditorDescriptor> {
        self.descriptors.iter().find(|d| d.accepts(meta))
    }
}

/// Erro da casca ao abrir ou salvar.
#[derive(Debug, Error)]
pub enum ShellError {
    #[error("erro de armazenamento: {0}")]
    Io(#[from] io::Error),
    #[error("nenhum editor registrado para {name} ({mime})")]
    UnsupportedEditor { name: String, mime: String },
}

/// Sessão de um documento aberto: destino, metadados e hash base.
///
/// `base_hash` é o SHA-256 (hex) do conteúdo como estava ao abrir — ou como
/// ficou no último salvamento normal. `None` significa que o destino não
/// existia (ou não foi aberto) nesta sessão.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentSession {
    path: PathBuf,
    meta: DocumentMeta,
    base_hash: Option<String>,
}

impl DocumentSession {
    #[must_use]
    pub fn new(path: PathBuf, base_hash: Option<String>) -> Self {
        let meta = DocumentMeta::from_path(&path);
        Self {
            path,
            meta,
            base_hash,
        }
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    #[must_use]
    pub fn meta(&self) -> &DocumentMeta {
        &self.meta
    }

    #[must_use]
    pub fn base_hash(&self) -> Option<&str> {
        self.base_hash.as_deref()
    }
}

/// Resultado de um salvamento pela casca.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveOutcome {
    /// Gravado no destino da sessão.
    Saved { path: PathBuf },
    /// Destino divergiu da base: nada foi sobrescrito e os bytes do editor
    /// foram gravados na cópia de conflito ao lado.
    Conflict {
        path: PathBuf,
        conflict_path: PathBuf,
    },
}

impl SaveOutcome {
    #[must_use]
    pub fn is_conflict(&self) -> bool {
        matches!(self, Self::Conflict { .. })
    }
}

/// SHA-256 dos bytes, em hex minúsculo. É o hash do contrato da casca
/// (SPEC-002); o BLAKE3 do vault é índice interno, papel distinto.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

/// Nome da cópia de conflito ao lado do destino:
/// `nome.conflito-<rótulo>.ext` (rótulo `AAAAMMDD-HHMM` no uso real).
#[must_use]
pub fn conflict_path_for(path: &Path, label: &str) -> PathBuf {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "documento".to_string());
    let file_name = match path.extension().and_then(|ext| ext.to_str()) {
        Some(extension) => format!("{stem}.conflito-{label}.{extension}"),
        None => format!("{stem}.conflito-{label}"),
    };
    path.with_file_name(file_name)
}

/// A casca: storage + registro de editores + regra de conflito.
#[derive(Debug)]
pub struct EditorShell<S: Storage> {
    storage: S,
    registry: EditorRegistry,
}

impl<S: Storage> EditorShell<S> {
    pub fn new(storage: S) -> Self {
        Self {
            storage,
            registry: EditorRegistry::new(),
        }
    }

    pub fn register_editor(&mut self, descriptor: EditorDescriptor) {
        self.registry.register(descriptor);
    }

    #[must_use]
    pub fn editor_for(&self, meta: &DocumentMeta) -> Option<&EditorDescriptor> {
        self.registry.find(meta)
    }

    #[must_use]
    pub fn storage(&self) -> &S {
        &self.storage
    }

    /// Abre o destino: lê os bytes, confere editor registrado e guarda o
    /// hash base na sessão devolvida.
    pub fn open(&self, path: &Path) -> Result<(Document, DocumentSession), ShellError> {
        let meta = DocumentMeta::from_path(path);
        if self.registry.find(&meta).is_none() {
            return Err(ShellError::UnsupportedEditor {
                name: meta.name,
                mime: meta.mime,
            });
        }
        let bytes = self.storage.read(path)?;
        let session = DocumentSession {
            path: path.to_path_buf(),
            meta: meta.clone(),
            base_hash: Some(sha256_hex(&bytes)),
        };
        Ok((Document { meta, bytes }, session))
    }

    /// Sessão para destino ainda inexistente (arquivo novo), sem hash base.
    #[must_use]
    pub fn open_new(&self, path: &Path) -> DocumentSession {
        DocumentSession::new(path.to_path_buf(), None)
    }

    /// Salva com o rótulo de conflito da hora local atual.
    pub fn save(
        &self,
        session: &mut DocumentSession,
        bytes: &[u8],
    ) -> Result<SaveOutcome, ShellError> {
        let label = chrono::Local::now().format("%Y%m%d-%H%M").to_string();
        self.save_at(session, bytes, &label)
    }

    /// Salva aplicando a regra de conflito, com rótulo explícito para a
    /// cópia (testes determinísticos; o uso real passa por [`Self::save`]).
    pub fn save_at(
        &self,
        session: &mut DocumentSession,
        bytes: &[u8],
        conflict_label: &str,
    ) -> Result<SaveOutcome, ShellError> {
        let current_hash = match self.storage.read(&session.path) {
            Ok(current) => Some(sha256_hex(&current)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => return Err(ShellError::Io(error)),
        };
        let new_hash = sha256_hex(bytes);

        if current_hash == session.base_hash || current_hash.as_deref() == Some(&new_hash) {
            // Destino como a sessão o deixou, ou já com exatamente estes
            // bytes: gravar (ou confirmar) sem cópia de conflito.
            if current_hash.as_deref() != Some(&new_hash) {
                match self.storage.write(&session.path, bytes) {
                    Ok(()) => {}
                    // Escrita condicional recusou: o destino mudou entre a
                    // releitura acima e a gravação (janela TOCTOU, #57).
                    // Nada foi sobrescrito; cai para a cópia de conflito.
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                        return self.write_conflict_copy(session, bytes, conflict_label);
                    }
                    Err(error) => return Err(ShellError::Io(error)),
                }
            }
            session.base_hash = Some(new_hash);
            return Ok(SaveOutcome::Saved {
                path: session.path.clone(),
            });
        }

        // Divergiu da base: alteração, remoção ou criação externa. Não
        // sobrescreve; grava cópia ao lado e mantém a base intacta.
        self.write_conflict_copy(session, bytes, conflict_label)
    }

    /// Salvar Como explícito: a usuária escolheu o destino, então a sessão
    /// faz rebase para o conteúdo atual dele e grava. A regra de conflito
    /// protege contra mudança externa não vista, não contra escolha
    /// explícita de destino.
    pub fn save_as(
        &self,
        session: &mut DocumentSession,
        new_path: &Path,
        bytes: &[u8],
    ) -> Result<SaveOutcome, ShellError> {
        let base_hash = match self.storage.read(new_path) {
            Ok(current) => Some(sha256_hex(&current)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => return Err(ShellError::Io(error)),
        };
        session.path = new_path.to_path_buf();
        session.meta = DocumentMeta::from_path(new_path);
        session.base_hash = base_hash;
        self.save(session, bytes)
    }

    /// Grava os bytes na cópia de conflito ao lado do destino, sem atualizar
    /// a base da sessão. Se a cópia escolhida aparecer entre o `exists` e a
    /// escrita condicional, tenta o próximo sufixo em vez de sobrescrever.
    fn write_conflict_copy(
        &self,
        session: &DocumentSession,
        bytes: &[u8],
        conflict_label: &str,
    ) -> Result<SaveOutcome, ShellError> {
        let mut suffix = 1_u64;
        loop {
            let label = if suffix == 1 {
                conflict_label.to_string()
            } else {
                format!("{conflict_label}-{suffix}")
            };
            let candidate = conflict_path_for(&session.path, &label);
            if !self.storage.exists(&candidate) {
                match self.storage.write(&candidate, bytes) {
                    Ok(()) => {
                        return Ok(SaveOutcome::Conflict {
                            path: session.path.clone(),
                            conflict_path: candidate,
                        });
                    }
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                    Err(error) => return Err(ShellError::Io(error)),
                }
            }
            suffix += 1;
        }
    }
}
