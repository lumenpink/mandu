//! Sintaxe de citação do contrato de referências v1 (#83, seção 6),
//! picker em três passos (seção 8) e migração de citações soltas
//! (seção 10). Tudo aqui é domínio puro: quem renderiza ou captura
//! tecla consome estas estruturas.

use crate::refs::{Excerpt, Reference};
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// Sintaxe de citação (seção 6)
// ---------------------------------------------------------------------------

/// Atributo `page=` de uma citação (seção 6.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PageChoice {
    /// `page=auto`: página do extrato, mesmo se o documento desligou.
    Auto,
    /// `page=none`: sem página nesta citação.
    None,
    /// `page=137`: página arbitrária, sempre vence.
    Value(String),
}

/// Uma citação reconhecida num documento.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Citation {
    pub citekey: String,
    /// Chave do extrato (depois de `extrato-`), quando a citação aponta
    /// para um extrato: `[@k#^extrato-CHAVE]`.
    pub excerpt_key: Option<String>,
    pub page: Option<PageChoice>,
    /// Localizador livre (`p. 42`, `cap. 3`, `pp. 42-45`).
    pub locator: Option<String>,
    /// Forma narrativa: `@k` solta fora de colchetes.
    pub narrative: bool,
    /// `[-@k]`: suprime o autor.
    pub suppress_author: bool,
    /// Modo direto: `![@k#^extrato-...]` expande o texto do extrato.
    pub direct: bool,
    /// Intervalo de bytes da citação no texto de origem.
    pub start: usize,
    pub end: usize,
}

fn is_citekey_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ':')
}

fn read_citekey(text: &str) -> usize {
    text.chars().take_while(|&c| is_citekey_char(c)).count()
}

/// Reconhece as citações do texto na sintaxe da seção 6.
///
/// Formas entre colchetes são reconhecidas mesmo com citekey fora de
/// `known` (citação não resolvida é diagnóstico de quem renderiza,
/// nunca silêncio). A forma narrativa `@k` solta só vale para citekey
/// conhecida — e-mail e menção comum não são citação.
#[must_use]
pub fn parse_citations(text: &str, known_citekeys: &[String]) -> Vec<Citation> {
    let mut citations = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let direct =
            bytes[i] == b'!' && bytes.get(i + 1) == Some(&b'[') && text[i + 2..].contains('@');
        if bytes[i] == b'[' || direct {
            let open = if direct { i + 1 } else { i };
            if let Some(close_rel) = text[open..].find(']') {
                let inside = &text[open + 1..open + close_rel];
                if inside.contains('@') {
                    let before = citations.len();
                    for segment in inside.split(';') {
                        if let Some(c) = parse_bracket_segment(segment, direct) {
                            citations.push(Citation {
                                start: i,
                                end: open + close_rel + 1,
                                ..c
                            });
                        }
                    }
                    if citations.len() > before {
                        i = open + close_rel + 1;
                        continue;
                    }
                }
            }
        }
        if bytes[i] == b'@' {
            let boundary = i == 0
                || text[..i]
                    .ends_with(|c: char| c.is_whitespace() || c == '(' || c == '{' || c == '[');
            if boundary {
                let rest = &text[i + 1..];
                let n = read_citekey(rest);
                if n > 0 {
                    let key = &rest[..rest.char_indices().nth(n).map_or(rest.len(), |(b, _)| b)];
                    if known_citekeys.iter().any(|k| k == key) {
                        citations.push(Citation {
                            citekey: key.to_string(),
                            excerpt_key: None,
                            page: None,
                            locator: None,
                            narrative: true,
                            suppress_author: false,
                            direct: false,
                            start: i,
                            end: i + 1 + key.len(),
                        });
                        i += 1 + key.len();
                        continue;
                    }
                }
            }
        }
        i += text[i..].chars().next().map_or(1, char::len_utf8);
    }
    citations
}

fn parse_bracket_segment(segment: &str, direct: bool) -> Option<Citation> {
    let segment = segment.trim();
    let at = segment.find('@')?;
    let suppress_author = segment[..at].trim_end().ends_with('-');
    let rest = &segment[at + 1..];
    let n = read_citekey(rest);
    if n == 0 {
        return None;
    }
    let key_end = rest.char_indices().nth(n).map_or(rest.len(), |(b, _)| b);
    let citekey = rest[..key_end].to_string();
    let mut tail = &rest[key_end..];

    let mut excerpt_key = None;
    if let Some(stripped) = tail.strip_prefix("#^extrato-") {
        let m = stripped.chars().take_while(|&c| is_citekey_char(c)).count();
        let eend = stripped
            .char_indices()
            .nth(m)
            .map_or(stripped.len(), |(b, _)| b);
        excerpt_key = Some(stripped[..eend].to_string());
        tail = &stripped[eend..];
    }

    let mut page = None;
    let mut locator = None;
    let tail = tail.trim().trim_start_matches(',').trim();
    if let Some(value) = tail.strip_prefix("page=") {
        let value = value.trim();
        page = Some(match value {
            "none" => PageChoice::None,
            "auto" => PageChoice::Auto,
            other => PageChoice::Value(other.to_string()),
        });
    } else if !tail.is_empty() {
        locator = Some(tail.to_string());
    }

    Some(Citation {
        citekey,
        excerpt_key,
        page,
        locator,
        narrative: false,
        suppress_author,
        direct,
        start: 0,
        end: 0,
    })
}

/// O documento desliga páginas no frontmatter com
/// `referencias.pagina: ocultar` (seção 6.3).
#[must_use]
pub fn document_hides_pages(content: &str) -> bool {
    let (fm, _) = crate::vault::Vault::extract_frontmatter(content);
    fm.and_then(|v| {
        v.get("referencias")
            .and_then(|r| r.get("pagina"))
            .and_then(serde_yaml::Value::as_str)
            .map(|s| s.eq_ignore_ascii_case("ocultar"))
    })
    .unwrap_or(false)
}

/// Resolve a página exibida de uma citação, na precedência da seção
/// 6.3: atributo `page=` da citação vence; depois o desligamento do
/// documento; por fim a página do extrato ou do localizador.
#[must_use]
pub fn resolve_page(
    doc_hides_pages: bool,
    citation: &Citation,
    excerpt: Option<&Excerpt>,
) -> Option<String> {
    match &citation.page {
        Some(PageChoice::Value(v)) => return Some(v.clone()),
        Some(PageChoice::None) => return None,
        Some(PageChoice::Auto) => return excerpt.and_then(|e| e.page_label.clone()),
        None => {}
    }
    if doc_hides_pages {
        return None;
    }
    if let Some(excerpt) = excerpt {
        return excerpt.page_label.clone();
    }
    citation.locator.as_ref().map(|loc| {
        loc.trim()
            .trim_start_matches("pp. ")
            .trim_start_matches("p. ")
            .trim()
            .to_string()
    })
}

// ---------------------------------------------------------------------------
// Picker em três passos (seção 8)
// ---------------------------------------------------------------------------

/// Passo atual do citation picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerStep {
    /// 1: escolher a referência.
    Reference,
    /// 2: escolher página ou extrato.
    ExcerptPage,
    /// 3: escolher o modo de inserção.
    Mode,
}

/// Modo de inserção do passo 3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerMode {
    /// Citação simples da referência: `[@k]`.
    Simple,
    /// Só a referência do extrato: `[@k#^extrato-...]`.
    ExcerptReference,
    /// Citação direta completa: `![@k#^extrato-...]`.
    Direct,
}

/// Máquina de estado do citation picker, igual em todas as interfaces:
/// as telas só pintam o estado e traduzem tecla para estes métodos.
#[derive(Debug, Clone)]
pub struct CitationPicker {
    pub step: PickerStep,
    pub query: String,
    pub results: Vec<Reference>,
    pub selected_reference: Option<usize>,
    pub selected_excerpt: Option<usize>,
    /// Campo de página do passo 2: pré-preenchido com a página do
    /// extrato escolhido, editável.
    pub page: Option<String>,
    /// Página removida no passo 2 (Ctrl+P): vira `page=none`.
    pub page_removed: bool,
    pub mode: PickerMode,
    pub narrative: bool,
    pub allowed_collections: Option<Vec<String>>,
    pub filter_by_collections: bool,
    /// Padrão do documento que cita (seção 6.3): com
    /// `referencias.pagina: ocultar` no frontmatter, a citação nasce
    /// sem página (`page=none`); reativar a página no picker emite
    /// `page=auto`. As interfaces ligam isto ao abrir o picker.
    pub doc_hides_pages: bool,
    references: Vec<Reference>,
}

impl CitationPicker {
    /// Abre no passo 1. `allowed_collections` são as coleções declaradas
    /// no documento que cita; havendo, o filtro inicial é por elas.
    #[must_use]
    pub fn new(references: Vec<Reference>, allowed_collections: Option<Vec<String>>) -> Self {
        let filter_by_collections = allowed_collections.is_some();
        let mut picker = Self {
            step: PickerStep::Reference,
            query: String::new(),
            results: Vec::new(),
            selected_reference: None,
            selected_excerpt: None,
            page: None,
            page_removed: false,
            mode: PickerMode::Simple,
            narrative: false,
            allowed_collections,
            filter_by_collections,
            doc_hides_pages: false,
            references,
        };
        picker.refresh_results();
        picker
    }

    fn base_references(&self) -> Vec<Reference> {
        if self.filter_by_collections {
            if let Some(allowed) = &self.allowed_collections {
                return self
                    .references
                    .iter()
                    .filter(|r| r.collections.iter().any(|c| allowed.contains(c)))
                    .cloned()
                    .collect();
            }
        }
        self.references.clone()
    }

    /// Recalcula os resultados do passo 1: busca por citekey, título,
    /// autor e ano (todas as palavras da busca precisam casar).
    pub fn refresh_results(&mut self) {
        let base = self.base_references();
        let query = self.query.trim().to_lowercase();
        if query.is_empty() {
            self.results = base;
            return;
        }
        let words: Vec<&str> = query.split_whitespace().collect();
        self.results = base
            .into_iter()
            .filter(|r| {
                let mut haystack =
                    format!("{} {} ", r.citekey.to_lowercase(), r.title.to_lowercase());
                for author in r.authors.iter().chain(r.editors.iter()) {
                    haystack.push_str(&author.display().to_lowercase());
                    haystack.push(' ');
                }
                if let Some(year) = r.year {
                    haystack.push_str(&year.to_string());
                }
                words.iter().all(|w| haystack.contains(w))
            })
            .collect();
    }

    /// Alterna o filtro de coleções do documento / todas (Tab).
    pub fn toggle_collections_filter(&mut self) {
        if self.allowed_collections.is_some() {
            self.filter_by_collections = !self.filter_by_collections;
            self.refresh_results();
        }
    }

    /// Confirma a referência `index` dos resultados e avança ao passo 2.
    ///
    /// # Errors
    /// Índice fora dos resultados atuais.
    pub fn choose_reference(&mut self, index: usize) -> Result<(), String> {
        if index >= self.results.len() {
            return Err("referência fora da lista de resultados".to_string());
        }
        self.selected_reference = Some(index);
        self.selected_excerpt = None;
        self.page = None;
        self.page_removed = false;
        self.mode = PickerMode::Simple;
        self.step = PickerStep::ExcerptPage;
        Ok(())
    }

    /// Escolhe o extrato `index` da referência: a página do campo é
    /// pré-preenchida com a página dele. Avança ao passo 3.
    ///
    /// # Errors
    /// Sem referência escolhida ou índice fora dos extratos dela.
    pub fn choose_excerpt(&mut self, index: usize) -> Result<(), String> {
        let reference = self
            .current_reference()
            .ok_or("nenhuma referência escolhida")?;
        let excerpt = reference
            .excerpts
            .get(index)
            .ok_or("extrato fora da lista")?;
        self.page = excerpt.page_label.clone();
        // Documento que oculta páginas: a citação nasce sem página.
        self.page_removed = self.doc_hides_pages;
        self.selected_excerpt = Some(index);
        self.mode = PickerMode::ExcerptReference;
        self.step = PickerStep::Mode;
        Ok(())
    }

    /// Opção "sem extrato" do passo 2: avança ao passo 3 no modo simples.
    pub fn choose_no_excerpt(&mut self) {
        self.selected_excerpt = None;
        self.page = None;
        // Documento que oculta páginas: a citação nasce sem página.
        self.page_removed = self.doc_hides_pages;
        self.mode = PickerMode::Simple;
        self.step = PickerStep::Mode;
    }

    /// Referência efetivamente escolhida (pela seleção do passo 1).
    #[must_use]
    pub fn current_reference(&self) -> Option<&Reference> {
        self.selected_reference
            .and_then(|idx| self.results.get(idx))
    }

    /// Extrato efetivamente escolhido, quando há.
    #[must_use]
    pub fn current_excerpt(&self) -> Option<&Excerpt> {
        let reference = self.current_reference()?;
        self.selected_excerpt
            .and_then(|idx| reference.excerpts.get(idx))
    }

    /// Ctrl+P: remove a página da citação sendo montada; de novo,
    /// restaura a página do extrato.
    pub fn toggle_page_off(&mut self) {
        if self.page_removed {
            self.page_removed = false;
            self.page = self.current_excerpt().and_then(|e| e.page_label.clone());
        } else {
            self.page_removed = true;
        }
    }

    /// Esc: volta um passo. No passo 1, devolve `false` (cancelar).
    pub fn back(&mut self) -> bool {
        match self.step {
            PickerStep::Mode => {
                self.step = PickerStep::ExcerptPage;
                true
            }
            PickerStep::ExcerptPage => {
                self.step = PickerStep::Reference;
                true
            }
            PickerStep::Reference => false,
        }
    }

    /// A sintaxe exata da seção 6 para a citação montada.
    #[must_use]
    pub fn build_syntax(&self) -> String {
        let Some(reference) = self.current_reference() else {
            return String::new();
        };
        let citekey = &reference.citekey;
        let excerpt = self.current_excerpt();

        let page_suffix = if self.page_removed {
            ", page=none".to_string()
        } else if let (Some(page), Some(excerpt)) = (&self.page, excerpt) {
            if excerpt.page_label.as_ref() != Some(page) {
                format!(", page={page}")
            } else if self.doc_hides_pages {
                // Página restaurada num documento que as oculta:
                // reativar explicitamente (seção 6.3, precedência 1).
                ", page=auto".to_string()
            } else {
                String::new()
            }
        } else {
            String::new()
        };

        match (self.mode, excerpt) {
            (PickerMode::Direct, Some(excerpt)) => {
                format!("![@{citekey}#^extrato-{}{page_suffix}]", excerpt.key)
            }
            (PickerMode::ExcerptReference, Some(excerpt)) => {
                format!("[@{citekey}#^extrato-{}{page_suffix}]", excerpt.key)
            }
            _ if self.narrative => format!("@{citekey}"),
            _ => format!("[@{citekey}{page_suffix}]"),
        }
    }
}

// ---------------------------------------------------------------------------
// Migração de citações soltas (seção 10)
// ---------------------------------------------------------------------------

/// Um item do relatório de migração: o que mudou e onde.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationEntry {
    /// Linha (1-based) da citação migrada.
    pub line: usize,
    pub citekey: String,
}

/// Converte citações narrativas soltas `@citekey` conhecidas para a
/// forma `[@citekey]`, com relatório. Não toca em: citação já entre
/// colchetes, e-mail/menção (sem fronteira de citação), código inline
/// nem blocos de código cercados.
#[must_use]
pub fn migrate_bare_citations(
    text: &str,
    known_citekeys: &[String],
) -> (String, Vec<MigrationEntry>) {
    let mut report = Vec::new();
    let mut out_lines: Vec<String> = Vec::new();
    let mut in_fence = false;

    for (line_idx, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            out_lines.push(line.to_string());
            continue;
        }
        if in_fence {
            out_lines.push(line.to_string());
            continue;
        }
        out_lines.push(migrate_line(
            line,
            known_citekeys,
            line_idx + 1,
            &mut report,
        ));
    }

    let mut result = out_lines.join("\n");
    if text.ends_with('\n') {
        result.push('\n');
    }
    (result, report)
}

fn migrate_line(
    line: &str,
    known_citekeys: &[String],
    line_number: usize,
    report: &mut Vec<MigrationEntry>,
) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_code = false;
    let mut bracket_depth: i32 = 0;
    let mut chars = line.char_indices().peekable();

    while let Some((idx, c)) = chars.next() {
        match c {
            '`' => {
                in_code = !in_code;
                out.push(c);
            }
            '[' if !in_code => {
                bracket_depth += 1;
                out.push(c);
            }
            ']' if !in_code => {
                bracket_depth = (bracket_depth - 1).max(0);
                out.push(c);
            }
            '@' if !in_code && bracket_depth == 0 => {
                let boundary = idx == 0
                    || line[..idx].ends_with(|p: char| p.is_whitespace() || p == '(' || p == '{');
                let rest = &line[idx + 1..];
                let n = read_citekey(rest);
                let key = if n > 0 {
                    let eend = rest.char_indices().nth(n).map_or(rest.len(), |(b, _)| b);
                    &rest[..eend]
                } else {
                    ""
                };
                if boundary && known_citekeys.iter().any(|k| k == key) {
                    out.push_str(&format!("[@{key}]"));
                    report.push(MigrationEntry {
                        line: line_number,
                        citekey: key.to_string(),
                    });
                    // Consome os caracteres da citekey já emitidos.
                    let mut consumed = 0;
                    while consumed < n {
                        chars.next();
                        consumed += 1;
                    }
                } else {
                    out.push(c);
                }
            }
            _ => out.push(c),
        }
    }
    out
}
