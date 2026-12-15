//! Serviço de aplicação do Mandu (#68): as regras que as interfaces
//! compartilham — varredura e indexação do vault, política de
//! salvamento de nota, busca, filtro de citações, resolução de link e
//! exportação — moram aqui, no core. Interface é estado de tela e
//! tecla; domínio é isto.

use crate::linter::Linter;
use crate::refs::{FuzzySearcher, ReferenceMd};
#[cfg(feature = "storage-local")]
use crate::vault::{Note, Vault};
use std::path::{Path, PathBuf};

/// Varre o vault e devolve as notas; caminho ausente ou não-diretório
/// devolve lista vazia (o zero-config do Mandu abre mesmo assim).
/// É varredura de disco (`Vault::scan`), por isso exige `storage-local`;
/// o restante deste serviço é puro e fica sempre disponível (#98).
#[cfg(feature = "storage-local")]
#[must_use]
pub fn scan_vault(vault_path: Option<&Path>) -> Vec<Note> {
    let Some(path) = vault_path else {
        return Vec::new();
    };
    if !path.is_dir() {
        return Vec::new();
    }
    Vault::new(path).scan().unwrap_or_default()
}

/// Política única de salvamento de nota do Mandu (contrato de
/// referências 1.8 e regime geral): frontmatter sempre presente,
/// campo `modified` atualizado, quebras LF e newline final.
#[must_use]
pub fn prepare_note_save(content: &str, timestamp: &str) -> String {
    Linter::apply_save_hooks(content, timestamp)
}

/// Filtra itens de busca `(caminho, título)` pela consulta, com o
/// fuzzy do core sobre "título | caminho". Consulta vazia devolve
/// todos, na ordem original.
#[must_use]
pub fn filter_search_items(items: &[(PathBuf, String)], query: &str) -> Vec<(PathBuf, String)> {
    if query.is_empty() {
        return items.to_vec();
    }
    let candidate_strings: Vec<String> = items
        .iter()
        .map(|(path, title)| format!("{} | {}", title, path.display()))
        .collect();
    let matched = FuzzySearcher::match_candidates(query, &candidate_strings);
    let mut sorted = Vec::new();
    for m in matched {
        if let Some(idx) = candidate_strings.iter().position(|c| c == &m) {
            sorted.push(items[idx].clone());
        }
    }
    sorted
}

/// Filtra as referências do picker de citações: primeiro o filtro de
/// coleções do documento (quando ligado), depois a busca por
/// citekey/título (o `@` inicial da consulta é ignorado).
#[must_use]
pub fn filter_citation_references(
    references: &[ReferenceMd],
    query: &str,
    allowed_collections: Option<&[String]>,
    filter_by_collections: bool,
) -> Vec<ReferenceMd> {
    let base: Vec<ReferenceMd> = if filter_by_collections {
        if let Some(allowed) = allowed_collections {
            references
                .iter()
                .filter(|r| r.collections.iter().any(|c| allowed.contains(c)))
                .cloned()
                .collect()
        } else {
            references.to_vec()
        }
    } else {
        references.to_vec()
    };

    if query.is_empty() {
        return base;
    }
    let clean_query = query.trim_start_matches('@').trim();
    let candidates: Vec<String> = base
        .iter()
        .map(|r| format!("{} {}", r.citekey, r.title))
        .collect();
    let matches = FuzzySearcher::match_candidates(clean_query, &candidates);
    let mut res = Vec::new();
    let mut used = std::collections::HashSet::new();
    for m in matches {
        if let Some((idx, r)) = base
            .iter()
            .enumerate()
            .find(|(i, r)| !used.contains(i) && format!("{} {}", r.citekey, r.title) == m)
        {
            used.insert(idx);
            res.push(r.clone());
        }
    }
    res
}

/// Alvo de link/citação sob o cursor: primeiro a linha do cursor;
/// sem alvo nela, o texto inteiro (a regra que a TUI usava).
#[must_use]
pub fn target_under_cursor(lines: &[String], cursor: usize, full_text: &str) -> Option<String> {
    lines
        .get(cursor)
        .and_then(|l| crate::peek::extract_peek_target(l))
        .or_else(|| crate::peek::extract_peek_target(full_text))
}

/// Exporta a nota para PDF pelo motor do Joaju, devolvendo o caminho
/// do PDF ou a mensagem de erro pronta para exibição.
pub fn export_note_pdf(path: &Path) -> Result<PathBuf, String> {
    crate::preview::PreviewEngine::export_note_to_pdf(path, None).map_err(|e| format!("{e}"))
}

#[cfg(feature = "storage-local")]
mod with_db {
    use super::{Path, PathBuf};
    use crate::db::ManduDb;
    use crate::vault::Note;

    /// Indexa uma nota e, se ela for referência pelos diretórios
    /// configurados, também a referência enxuta dela.
    pub fn index_note(db: &ManduDb, note: &Note, reference_dirs: &[String]) {
        let _ = db.index_note(note);
        if let Some(r) =
            crate::refs::extract_reference_from_note_with_custom_dirs(note, reference_dirs)
        {
            let _ = db.index_reference(&r);
        }
    }

    /// Indexa todas as notas varridas (e as referências entre elas).
    pub fn index_notes(db: &ManduDb, notes: &[Note], reference_dirs: &[String]) {
        for note in notes {
            index_note(db, note, reference_dirs);
        }
    }

    /// Reindexa a nota recém-salva e a devolve parseada, para a
    /// interface atualizar contadores sem reparsificar por conta.
    pub fn reindex_saved_note(db: Option<&ManduDb>, path: &Path, saved_content: &str) -> Note {
        let note = crate::vault::Vault::parse_note_content(path, saved_content);
        if let Some(db) = db {
            let _ = db.index_note(&note);
        }
        note
    }

    /// Resolve o alvo de link/citação para o caminho da nota destino.
    #[must_use]
    pub fn resolve_link(db: &ManduDb, target: &str, vault_path: Option<&Path>) -> Option<PathBuf> {
        crate::peek::resolve_target_path(db, target, vault_path)
    }

    /// Conteúdo de peek do alvo, quando ele resolve.
    #[must_use]
    pub fn peek_link(
        db: &ManduDb,
        target: &str,
        vault_path: Option<&Path>,
    ) -> Option<crate::peek::PeekContent> {
        crate::peek::peek_target(db, target, vault_path)
    }
}

#[cfg(feature = "storage-local")]
pub use with_db::{index_note, index_notes, peek_link, reindex_saved_note, resolve_link};
