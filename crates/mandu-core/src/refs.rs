//! Extrator e resolvedor de referências bibliográficas e links internos [[nota]].

use crate::vault::Note;
use nucleo::pattern::{CaseMatching, Normalization, Pattern};
use nucleo::{Matcher, Utf32Str};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InternalLink {
    pub target: String,
    pub alias: Option<String>,
    pub line_number: usize,
    pub context_snippet: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReferenceMd {
    pub citekey: String,
    pub note_path: String,
    pub doi: Option<String>,
    pub title: String,
    pub authors_json: Option<String>,
    pub year: Option<i32>,
    pub csl_yaml: Option<String>,
    pub collections: Vec<String>,
}

/// Extrai todos os links wiki [[alvo]] ou [[alvo|apelido]] com linha e contexto
#[must_use]
pub fn extract_wikilinks(content: &str) -> Vec<InternalLink> {
    let mut links = Vec::new();
    for (idx, line) in content.lines().enumerate() {
        if !line.contains("[[") {
            continue;
        }
        let line_number = idx + 1;
        let mut rest = line;
        while let Some(start) = rest.find("[[") {
            let after_open = &rest[start + 2..];
            if let Some(end) = after_open.find("]]") {
                let inside = &after_open[..end];
                let (target, alias) = if let Some(pipe_pos) = inside.find('|') {
                    (
                        inside[..pipe_pos].trim().to_string(),
                        Some(inside[pipe_pos + 1..].trim().to_string()),
                    )
                } else {
                    (inside.trim().to_string(), None)
                };

                if !target.is_empty() {
                    links.push(InternalLink {
                        target,
                        alias,
                        line_number,
                        context_snippet: line.trim().to_string(),
                    });
                }
                rest = &after_open[end + 2..];
            } else {
                break;
            }
        }
    }
    links
}

/// Extrai metadados bibliográficos de uma nota se for do tipo referência ou estiver em refs/
#[must_use]
pub fn extract_reference_from_note(note: &Note) -> Option<ReferenceMd> {
    extract_reference_from_note_with_custom_dir(note, None)
}

/// Extrai metadados bibliográficos de uma nota considerando diretório customizado de referências.
#[must_use]
pub fn extract_reference_from_note_with_custom_dir(
    note: &Note,
    custom_dir: Option<&str>,
) -> Option<ReferenceMd> {
    let fm_json = note.frontmatter_json.as_ref()?;
    let val: serde_json::Value = serde_json::from_str(fm_json).ok()?;

    let is_ref_type = val
        .get("tipo")
        .and_then(serde_json::Value::as_str)
        .is_some_and(|s| s.eq_ignore_ascii_case("referencia"))
        || val
            .get("type")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|s| s.eq_ignore_ascii_case("reference"));

    let path_str = note.path.to_string_lossy();
    let is_default_ref_path =
        path_str.contains("refs/@") || path_str.starts_with("refs/") || path_str.contains("/refs/");

    let is_custom_ref_path = custom_dir.is_some_and(|dir| {
        let clean = dir.trim_matches('/').trim();
        if clean.is_empty() {
            return false;
        }
        let pattern_at = format!("{clean}/@");
        let pattern_start = format!("{clean}/");
        let pattern_middle = format!("/{clean}/");
        path_str.contains(&pattern_at)
            || path_str.starts_with(&pattern_start)
            || path_str.contains(&pattern_middle)
    });

    if !is_ref_type && !is_default_ref_path && !is_custom_ref_path {
        return None;
    }

    let citekey = if let Some(ck) = val.get("citekey").and_then(serde_json::Value::as_str) {
        ck.trim_start_matches('@').to_string()
    } else {
        note.path
            .file_stem()
            .and_then(std::ffi::OsStr::to_str)
            .unwrap_or("unknown")
            .trim_start_matches('@')
            .to_string()
    };

    let title = val
        .get("titulo")
        .or_else(|| val.get("title"))
        .and_then(serde_json::Value::as_str)
        .map(ToString::to_string)
        .unwrap_or_else(|| note.title.clone());

    let doi = val
        .get("doi")
        .and_then(serde_json::Value::as_str)
        .map(ToString::to_string);

    let year = val
        .get("ano")
        .or_else(|| val.get("year"))
        .and_then(serde_json::Value::as_i64)
        .map(|y| y as i32);

    let authors_json = val
        .get("autores")
        .or_else(|| val.get("authors"))
        .map(ToString::to_string);

    let csl_yaml = Some(fm_json.clone());

    let collections = val
        .get("collections")
        .map(|v| match v {
            serde_json::Value::Array(arr) => arr
                .iter()
                .filter_map(serde_json::Value::as_str)
                .map(ToString::to_string)
                .collect(),
            serde_json::Value::String(s) => vec![s.clone()],
            _ => Vec::new(),
        })
        .unwrap_or_default();

    Some(ReferenceMd {
        citekey,
        note_path: path_str.to_string(),
        doi,
        title,
        authors_json,
        year,
        csl_yaml,
        collections,
    })
}

pub struct FuzzySearcher;

impl FuzzySearcher {
    /// Executa casamento aproximado usando nucleo ordenado por pontuação de relevância
    #[must_use]
    pub fn match_candidates(query: &str, candidates: &[String]) -> Vec<String> {
        if query.is_empty() {
            return candidates.to_vec();
        }

        let pattern = Pattern::parse(query, CaseMatching::Ignore, Normalization::Smart);
        let mut matcher = Matcher::default();
        let mut buf = Vec::new();

        let mut scored: Vec<(u32, String)> = candidates
            .iter()
            .filter_map(|c| {
                buf.clear();
                let utf32 = Utf32Str::new(c, &mut buf);
                pattern
                    .score(utf32, &mut matcher)
                    .map(|score| (score, c.clone()))
            })
            .collect();

        scored.sort_by_key(|a| std::cmp::Reverse(a.0));
        scored.into_iter().map(|(_, c)| c).collect()
    }
}

// ---------------------------------------------------------------------------
// Contrato de referências v1 (#83): modelo completo, extratos e índice
// ---------------------------------------------------------------------------

/// Autor estruturado do contrato (seção 4.2): pessoa é `family`+`given`;
/// instituição ou nome indecomponível é `literal`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthorName {
    pub family: Option<String>,
    pub given: Option<String>,
    pub literal: Option<String>,
}

impl AuthorName {
    /// Nome de exibição/busca: "Family, Given" ou o literal.
    #[must_use]
    pub fn display(&self) -> String {
        if let Some(literal) = &self.literal {
            return literal.clone();
        }
        match (&self.family, &self.given) {
            (Some(family), Some(given)) => format!("{family}, {given}"),
            (Some(family), None) => family.clone(),
            (None, Some(given)) => given.clone(),
            (None, None) => String::new(),
        }
    }
}

/// Anexo do item no Zotero (contrato 4.1).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReferenceAttachment {
    pub zotero_key: Option<String>,
    pub filename: Option<String>,
    pub content_type: Option<String>,
}

/// Extrato ancorado da nota de referência (contrato 5): texto selecionado
/// no Zotero com âncora estável `^extrato-{chave}`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Excerpt {
    /// Chave da anotação no Zotero (parte depois de `extrato-`).
    pub key: String,
    /// Âncora completa sem o `^`: `extrato-{chave}`.
    pub anchor: String,
    /// Rótulo de página como aparece no documento (`42`, `xii`, `42-43`).
    pub page_label: Option<String>,
    /// Índice físico da página no PDF (do link `zotero://open-pdf`).
    pub page_index: Option<u32>,
    /// Cor da anotação, quando registrada no cabeçalho.
    pub color: Option<String>,
    /// Texto fiel à seleção, sem o comentário.
    pub text: String,
    /// Comentário da pessoa sobre o extrato, separado do texto citado.
    pub comment: Option<String>,
    /// Arquivo embutido quando o extrato é imagem/desenho.
    pub image: Option<String>,
    /// Extrato apagado no Zotero: o bloco fica, marcado (contrato 5.1).
    pub removed: bool,
    /// Data da remoção na origem, quando o cabeçalho a traz.
    pub removed_on: Option<String>,
}

/// Referência bibliográfica completa do contrato v1 (seção 4).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reference {
    pub citekey: String,
    pub previous_citekeys: Vec<String>,
    pub zotero_key: String,
    pub zotero_version: Option<i64>,
    pub contract_version: Option<i64>,
    pub title: String,
    pub subtitle: Option<String>,
    pub authors: Vec<AuthorName>,
    pub editors: Vec<AuthorName>,
    pub translators: Vec<AuthorName>,
    pub year: Option<i32>,
    pub date: Option<String>,
    pub item_type: Option<String>,
    pub container_title: Option<String>,
    pub publisher: Option<String>,
    pub place: Option<String>,
    pub edition: Option<String>,
    pub volume: Option<String>,
    pub issue: Option<String>,
    pub pages: Option<String>,
    pub doi: Option<String>,
    pub isbn: Option<String>,
    pub issn: Option<String>,
    pub url: Option<String>,
    pub accessed: Option<String>,
    pub language: Option<String>,
    pub abstract_text: Option<String>,
    pub collections: Vec<String>,
    pub tags: Vec<String>,
    pub attachments: Vec<ReferenceAttachment>,
    pub author_links: Vec<String>,
    pub orphan_since: Option<String>,
    pub excerpts: Vec<Excerpt>,
    pub note_path: String,
    /// Frontmatter bruto em JSON: campo desconhecido é preservado aqui e
    /// pela política de salvamento, nunca descartado em silêncio (4.3).
    pub raw_frontmatter_json: Option<String>,
}

/// Diagnóstico barulhento do contrato (1.7): nada some em silêncio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReferenceDiagnostic {
    /// `type: reference` sem `citekey` do Better BibTeX: erro de
    /// sincronização a reportar; chave nenhuma é inventada (1.3).
    MissingCitekey { path: String },
    /// Referência sem `zotero_key`: a identidade estável falta (1.4).
    MissingZoteroKey { path: String, citekey: String },
    /// Citekey (atual ou alias) reivindicada por duas notas (3.3).
    DuplicateCitekey { citekey: String, paths: Vec<String> },
}

/// Resultado da análise de uma nota contra o contrato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReferenceAnalysis {
    NotReference,
    Reference(Box<Reference>),
    Invalid(ReferenceDiagnostic),
}

fn fm_str(val: &serde_json::Value, key: &str) -> Option<String> {
    val.get(key)
        .and_then(serde_json::Value::as_str)
        .map(ToString::to_string)
}

fn fm_i64(val: &serde_json::Value, key: &str) -> Option<i64> {
    val.get(key)
        .and_then(serde_json::Value::as_i64)
        .or_else(|| {
            val.get(key)
                .and_then(serde_json::Value::as_str)
                .and_then(|s| s.trim().parse::<i64>().ok())
        })
}

fn fm_str_list(val: &serde_json::Value, key: &str) -> Vec<String> {
    match val.get(key) {
        Some(serde_json::Value::Array(arr)) => arr
            .iter()
            .filter_map(serde_json::Value::as_str)
            .map(ToString::to_string)
            .collect(),
        Some(serde_json::Value::String(s)) => vec![s.clone()],
        _ => Vec::new(),
    }
}

fn fm_authors(val: &serde_json::Value, key: &str) -> Vec<AuthorName> {
    let Some(serde_json::Value::Array(arr)) = val.get(key) else {
        return Vec::new();
    };
    arr.iter()
        .map(|item| match item {
            serde_json::Value::String(s) => AuthorName {
                literal: Some(s.clone()),
                ..Default::default()
            },
            serde_json::Value::Object(_) => AuthorName {
                family: fm_str(item, "family"),
                given: fm_str(item, "given"),
                literal: fm_str(item, "literal"),
            },
            _ => AuthorName::default(),
        })
        .collect()
}

/// Analisa a nota contra o reconhecimento do contrato (3.2):
/// `type: reference`, ou `citekey` + `zotero_key` onde estiver.
#[must_use]
pub fn analyze_reference(note: &Note) -> ReferenceAnalysis {
    let Some(fm_json) = note.frontmatter_json.as_ref() else {
        return ReferenceAnalysis::NotReference;
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(fm_json) else {
        return ReferenceAnalysis::NotReference;
    };

    let is_type_ref = fm_str(&val, "type").is_some_and(|s| s.eq_ignore_ascii_case("reference"));
    let citekey = fm_str(&val, "citekey")
        .map(|s| s.trim_start_matches('@').trim().to_string())
        .filter(|s| !s.is_empty());
    let zotero_key = fm_str(&val, "zotero_key").filter(|s| !s.trim().is_empty());

    if !is_type_ref && !(citekey.is_some() && zotero_key.is_some()) {
        return ReferenceAnalysis::NotReference;
    }

    let path = note.path.to_string_lossy().into_owned();
    let Some(citekey) = citekey else {
        return ReferenceAnalysis::Invalid(ReferenceDiagnostic::MissingCitekey { path });
    };
    let Some(zotero_key) = zotero_key else {
        return ReferenceAnalysis::Invalid(ReferenceDiagnostic::MissingZoteroKey { path, citekey });
    };

    let attachments = match val.get("attachments") {
        Some(serde_json::Value::Array(arr)) => arr
            .iter()
            .map(|item| ReferenceAttachment {
                zotero_key: fm_str(item, "zotero_key"),
                filename: fm_str(item, "filename"),
                content_type: fm_str(item, "content_type"),
            })
            .collect(),
        _ => Vec::new(),
    };

    ReferenceAnalysis::Reference(Box::new(Reference {
        citekey,
        previous_citekeys: fm_str_list(&val, "citekeys_anteriores"),
        zotero_key,
        zotero_version: fm_i64(&val, "zotero_version"),
        contract_version: fm_i64(&val, "referencia_contrato"),
        title: fm_str(&val, "title").unwrap_or_else(|| note.title.clone()),
        subtitle: fm_str(&val, "subtitle"),
        authors: fm_authors(&val, "authors"),
        editors: fm_authors(&val, "editors"),
        translators: fm_authors(&val, "translators"),
        year: fm_i64(&val, "year").map(|y| y as i32),
        date: fm_str(&val, "date"),
        item_type: fm_str(&val, "item_type"),
        container_title: fm_str(&val, "container_title"),
        publisher: fm_str(&val, "publisher"),
        place: fm_str(&val, "place"),
        edition: fm_str(&val, "edition"),
        volume: fm_str(&val, "volume"),
        issue: fm_str(&val, "issue"),
        pages: fm_str(&val, "pages"),
        doi: fm_str(&val, "doi"),
        isbn: fm_str(&val, "isbn"),
        issn: fm_str(&val, "issn"),
        url: fm_str(&val, "url"),
        accessed: fm_str(&val, "accessed"),
        language: fm_str(&val, "language"),
        abstract_text: fm_str(&val, "abstract"),
        collections: fm_str_list(&val, "collections"),
        tags: fm_str_list(&val, "tags"),
        attachments,
        author_links: fm_str_list(&val, "author_links"),
        orphan_since: fm_str(&val, "zotero_orfa_desde"),
        excerpts: extract_excerpts(&note.body),
        note_path: path,
        raw_frontmatter_json: Some(fm_json.clone()),
    }))
}

/// Extrai a referência completa da nota, se ela for referência válida
/// do contrato. Nota reconhecida mas inválida devolve `None` aqui e o
/// diagnóstico aparece em [`ReferenceIndex::from_notes`].
#[must_use]
pub fn parse_reference(note: &Note) -> Option<Reference> {
    match analyze_reference(note) {
        ReferenceAnalysis::Reference(r) => Some(*r),
        _ => None,
    }
}

/// Lê os extratos ancorados do corpo da nota (contrato 5): callouts
/// `[!quote]`/`[!warning]` encabeçados por "Extrato", seguidos da linha
/// de âncora `^extrato-{chave}`. Bloco sem âncora não é citável e é
/// ignorado.
#[must_use]
pub fn extract_excerpts(body: &str) -> Vec<Excerpt> {
    let lines: Vec<&str> = body.lines().collect();
    let mut excerpts = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let is_header = line.starts_with("> [!") && line.contains("Extrato");
        if !is_header {
            i += 1;
            continue;
        }
        let mut excerpt = parse_excerpt_header(line);
        i += 1;
        let mut block_lines: Vec<String> = Vec::new();
        while i < lines.len() && lines[i].starts_with('>') {
            block_lines.push(
                lines[i]
                    .trim_start_matches('>')
                    .trim_start_matches(' ')
                    .to_string(),
            );
            i += 1;
        }
        // Âncora: próxima linha não vazia após o bloco.
        let mut j = i;
        while j < lines.len() && lines[j].trim().is_empty() {
            j += 1;
        }
        let anchor = (j < lines.len())
            .then(|| lines[j].trim())
            .and_then(|l| l.strip_prefix('^'))
            .filter(|a| a.starts_with("extrato-"));
        let Some(anchor) = anchor else {
            continue;
        };
        excerpt.anchor = anchor.to_string();
        excerpt.key = anchor.trim_start_matches("extrato-").to_string();

        // Texto e comentário separados pela primeira linha vazia do bloco;
        // embed de imagem sai do texto e vira o campo `image`.
        let mut text_lines: Vec<String> = Vec::new();
        let mut comment_lines: Vec<String> = Vec::new();
        let mut in_comment = false;
        for bl in block_lines {
            let trimmed = bl.trim();
            if trimmed.starts_with("![[") && trimmed.ends_with("]]") {
                excerpt.image = Some(trimmed[3..trimmed.len() - 2].to_string());
                continue;
            }
            if trimmed.is_empty() && !in_comment {
                in_comment = true;
                continue;
            }
            if in_comment {
                comment_lines.push(bl);
            } else {
                text_lines.push(bl);
            }
        }
        excerpt.text = text_lines.join("\n").trim().to_string();
        let comment = comment_lines.join("\n").trim().to_string();
        excerpt.comment = (!comment.is_empty()).then_some(comment);
        excerpts.push(excerpt);
    }
    excerpts
}

fn parse_excerpt_header(line: &str) -> Excerpt {
    let mut excerpt = Excerpt::default();
    // Parte depois de "Extrato", quebrada nos separadores "·".
    let Some(pos) = line.find("Extrato") else {
        return excerpt;
    };
    let rest = &line[pos + "Extrato".len()..];
    for segment in rest.split('·') {
        let segment = segment.trim().trim_end_matches(']');
        if let Some(date) = segment.strip_prefix("removido no Zotero em ") {
            excerpt.removed = true;
            excerpt.removed_on = Some(date.trim().to_string());
        } else if segment.contains("removido no Zotero") {
            excerpt.removed = true;
        } else if let Some(page) = segment.strip_prefix("p. ") {
            excerpt.page_label = Some(page.trim().to_string());
        } else if let Some(color) = segment.strip_prefix("cor: ") {
            excerpt.color = Some(color.trim().to_string());
        }
        if segment.contains("zotero://open-pdf") {
            if let Some(idx) = segment.find("page=") {
                let digits: String = segment[idx + 5..]
                    .chars()
                    .take_while(char::is_ascii_digit)
                    .collect();
                excerpt.page_index = digits.parse::<u32>().ok();
            }
        }
    }
    excerpt
}

/// Índice de referências do cofre com diagnósticos: resolve citekey
/// atual e aliases de `citekeys_anteriores` (contrato 3.3).
#[derive(Debug, Clone, Default)]
pub struct ReferenceIndex {
    pub references: Vec<Reference>,
    pub diagnostics: Vec<ReferenceDiagnostic>,
}

impl ReferenceIndex {
    /// Constrói o índice a partir das notas varridas, coletando
    /// diagnósticos em vez de descartar nota inválida em silêncio.
    #[must_use]
    pub fn from_notes(notes: &[Note]) -> Self {
        let mut index = Self::default();
        for note in notes {
            match analyze_reference(note) {
                ReferenceAnalysis::Reference(r) => index.insert(*r),
                ReferenceAnalysis::Invalid(d) => index.diagnostics.push(d),
                ReferenceAnalysis::NotReference => {}
            }
        }
        index
    }

    fn insert(&mut self, reference: Reference) {
        let mut claimed: Vec<(&str, &str)> = Vec::new(); // (chave, caminho dono)
        for existing in &self.references {
            claimed.push((existing.citekey.as_str(), existing.note_path.as_str()));
            for alias in &existing.previous_citekeys {
                claimed.push((alias.as_str(), existing.note_path.as_str()));
            }
        }
        let mut keys = vec![reference.citekey.as_str()];
        keys.extend(reference.previous_citekeys.iter().map(String::as_str));
        for key in keys {
            if let Some((_, owner)) = claimed.iter().find(|(k, _)| *k == key) {
                self.diagnostics
                    .push(ReferenceDiagnostic::DuplicateCitekey {
                        citekey: key.to_string(),
                        paths: vec![owner.to_string(), reference.note_path.clone()],
                    });
                return;
            }
        }
        self.references.push(reference);
    }

    /// Resolve citekey atual ou alias antigo para a referência.
    #[must_use]
    pub fn resolve(&self, citekey: &str) -> Option<&Reference> {
        self.references
            .iter()
            .find(|r| r.citekey == citekey)
            .or_else(|| {
                self.references
                    .iter()
                    .find(|r| r.previous_citekeys.iter().any(|a| a == citekey))
            })
    }

    /// `true` se a chave é alias antigo de alguma referência (citação
    /// desatualizada, contrato 3.3).
    #[must_use]
    pub fn is_outdated_alias(&self, citekey: &str) -> bool {
        self.references
            .iter()
            .any(|r| r.citekey != citekey && r.previous_citekeys.iter().any(|a| a == citekey))
    }

    /// Resolve o extrato de uma citação `(citekey, chave-do-extrato)`.
    #[must_use]
    pub fn resolve_excerpt(&self, citekey: &str, excerpt_key: &str) -> Option<&Excerpt> {
        self.resolve(citekey)?
            .excerpts
            .iter()
            .find(|e| e.key == excerpt_key)
    }

    /// Todas as citekeys conhecidas (atuais + aliases), para
    /// reconhecimento de citação narrativa e migração.
    #[must_use]
    pub fn known_citekeys(&self) -> Vec<String> {
        let mut keys = Vec::new();
        for r in &self.references {
            keys.push(r.citekey.clone());
            keys.extend(r.previous_citekeys.iter().cloned());
        }
        keys
    }
}

/// Caminhos de todas as notas com diagnóstico de indexação. Serve
/// para a montagem do picker: nota diagnosticada pelo contrato
/// (citekey ausente, `zotero_key` ausente ou citekey duplicada) não
/// volta ao picker pelo índice enxuto legado, que inventaria uma
/// citekey pelo nome do arquivo — o contrato proíbe chave inventada
/// (1.3); ela aparece só como diagnóstico.
#[must_use]
pub fn diagnostic_paths(diagnostics: &[ReferenceDiagnostic]) -> std::collections::HashSet<String> {
    let mut paths = std::collections::HashSet::new();
    for diagnostic in diagnostics {
        match diagnostic {
            ReferenceDiagnostic::MissingCitekey { path }
            | ReferenceDiagnostic::MissingZoteroKey { path, .. } => {
                paths.insert(path.clone());
            }
            ReferenceDiagnostic::DuplicateCitekey { paths: ps, .. } => {
                paths.extend(ps.iter().cloned());
            }
        }
    }
    paths
}

/// Converte a referência completa do contrato para o modelo enxuto
/// do índice (`ReferenceMd`), para renderização e compatibilidade.
/// Compartilhada por todas as interfaces que espelham o estado do
/// picker do core nos seus modelos de lista.
#[must_use]
pub fn reference_md_from_reference(r: &Reference) -> ReferenceMd {
    let authors = r
        .authors
        .iter()
        .map(AuthorName::display)
        .collect::<Vec<_>>()
        .join("; ");
    ReferenceMd {
        citekey: r.citekey.clone(),
        note_path: r.note_path.clone(),
        doi: r.doi.clone(),
        title: r.title.clone(),
        authors_json: if authors.is_empty() {
            None
        } else {
            Some(authors)
        },
        year: r.year,
        csl_yaml: r.raw_frontmatter_json.clone(),
        collections: r.collections.clone(),
    }
}

/// Converte o modelo enxuto do índice para a referência do contrato
/// (sem extratos: o índice enxuto não os guarda). Serve para as
/// referências que só estão no banco entrarem no picker do core.
#[must_use]
pub fn reference_from_md(md: &ReferenceMd) -> Reference {
    let mut reference = Reference {
        citekey: md.citekey.clone(),
        title: md.title.clone(),
        year: md.year,
        doi: md.doi.clone(),
        collections: md.collections.clone(),
        note_path: md.note_path.clone(),
        raw_frontmatter_json: md.csl_yaml.clone(),
        ..Default::default()
    };
    if let Some(authors) = &md.authors_json {
        reference.authors = vec![AuthorName {
            literal: Some(authors.clone()),
            ..Default::default()
        }];
    }
    reference
}

/// Como [`extract_reference_from_note_with_custom_dir`], aceitando a
/// lista de diretórios do contrato v1 (`references.dir` virou lista).
#[must_use]
pub fn extract_reference_from_note_with_custom_dirs(
    note: &Note,
    custom_dirs: &[String],
) -> Option<ReferenceMd> {
    custom_dirs
        .iter()
        .find_map(|dir| extract_reference_from_note_with_custom_dir(note, Some(dir)))
        .or_else(|| extract_reference_from_note_with_custom_dir(note, None))
}

// ---------------------------------------------------------------------------
// Referências sobre a casca (#67): coleta por Storage, sem vault local
// ---------------------------------------------------------------------------

/// Coleta as notas `.md` sob os diretórios de referências lendo pelo
/// storage da casca — é assim que a base que vive no Mocambo (WebDAV)
/// alimenta o mesmo índice do vault local, sem quebrar quem só tem
/// vault. Recursivo (subpastas livres, contrato 3.1), profundidade
/// máxima de 8 níveis. Devolve as notas e os erros por caminho:
/// diretório ilegível ou arquivo que falhou é reportado, nunca
/// descartado em silêncio, e não derruba o restante da coleta.
pub fn load_reference_notes_from_storage<S: crate::shell::Storage>(
    storage: &S,
    dirs: &[String],
) -> (Vec<Note>, Vec<String>) {
    let mut notes = Vec::new();
    let mut errors = Vec::new();
    for dir in dirs {
        let root = std::path::PathBuf::from(dir.trim_matches('/'));
        collect_from_storage_dir(storage, &root, 0, &mut notes, &mut errors);
    }
    (notes, errors)
}

fn collect_from_storage_dir<S: crate::shell::Storage>(
    storage: &S,
    dir: &std::path::Path,
    depth: usize,
    notes: &mut Vec<Note>,
    errors: &mut Vec<String>,
) {
    let entries = match storage.list(dir) {
        Ok(entries) => entries,
        Err(error) => {
            errors.push(format!("{}: {error}", dir.display()));
            return;
        }
    };
    for entry in entries {
        if entry.is_dir {
            if depth < 8 {
                collect_from_storage_dir(storage, &entry.path, depth + 1, notes, errors);
            }
            continue;
        }
        let is_md = entry
            .path
            .extension()
            .and_then(std::ffi::OsStr::to_str)
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"));
        if !is_md {
            continue;
        }
        match storage.read(&entry.path) {
            Ok(bytes) => match String::from_utf8(bytes) {
                Ok(content) => notes.push(crate::vault::Vault::parse_note_content(
                    &entry.path,
                    &content,
                )),
                Err(_) => errors.push(format!(
                    "{}: conteúdo não é UTF-8 válido",
                    entry.path.display()
                )),
            },
            Err(error) => errors.push(format!("{}: {error}", entry.path.display())),
        }
    }
}
