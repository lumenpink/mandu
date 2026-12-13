//! Parsing de blocos ricos (#69): tabelas, Typst e spans inline de
//! Markdown como estruturas de domínio, sem nenhuma dependência de
//! interface. Quem pinta (TUI hoje) consome estas estruturas e aplica
//! estilo; o parsing mora só aqui para nenhuma interface divergir.

use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// Tabelas CSV/TSV/pipe
// ---------------------------------------------------------------------------

/// Tabela já quebrada em células: primeira linha é o cabeçalho por
/// convenção de quem renderiza.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableData {
    pub rows: Vec<Vec<String>>,
}

impl TableData {
    /// Número de colunas da linha mais larga (mínimo 1).
    #[must_use]
    pub fn columns(&self) -> usize {
        self.rows.iter().map(Vec::len).max().unwrap_or(1).max(1)
    }
}

/// Quebra o corpo bruto de um bloco de tabela em células.
///
/// Linhas vazias e diretivas `%%` são descartadas. Cada linha é quebrada
/// por TAB, senão por vírgula, senão por pipe (células vazias do pipe são
/// descartadas), nesta ordem de precedência.
#[must_use]
pub fn parse_table(raw_body: &str) -> TableData {
    let rows = raw_body
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("%%"))
        .map(|l| {
            if l.contains('\t') {
                l.split('\t').map(|s| s.trim().to_string()).collect()
            } else if l.contains(',') {
                l.split(',').map(|s| s.trim().to_string()).collect()
            } else if l.contains('|') {
                l.split('|')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToString::to_string)
                    .collect()
            } else {
                vec![l.to_string()]
            }
        })
        .collect();
    TableData { rows }
}

// ---------------------------------------------------------------------------
// Matemática
// ---------------------------------------------------------------------------

/// Traduz nomes e operadores ASCII de fórmula para símbolos Unicode.
#[must_use]
pub fn format_math_symbols(formula: &str) -> String {
    formula
        .replace("log_2", "log₂")
        .replace("log_10", "log₁₀")
        .replace("sqrt", "√")
        .replace("alpha", "α")
        .replace("beta", "β")
        .replace("gamma", "γ")
        .replace("delta", "δ")
        .replace("sigma", "σ")
        .replace("omega", "ω")
        .replace("pi", "π")
        .replace("!=", "≠")
        .replace("<=", "≤")
        .replace(">=", "≥")
        .replace("->", "→")
        .replace("=>", "⇒")
        .replace("times", "×")
}

// ---------------------------------------------------------------------------
// Typst: tabela #table(...) e spans inline
// ---------------------------------------------------------------------------

/// Tabela Typst extraída de `#table(...)`: colunas declaradas e células
/// já limpas de marcadores `*`/`_`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypstTable {
    pub columns: usize,
    pub cells: Vec<String>,
}

impl TypstTable {
    /// Serializa as células como TSV (linhas de `columns` células),
    /// formato que [`parse_table`] e os renderizadores já consomem.
    #[must_use]
    pub fn to_tsv(&self) -> String {
        self.cells
            .chunks(self.columns.max(1))
            .map(|chunk| chunk.join("\t"))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Extrai colunas e células de uma chamada `#table(...)` do Typst.
/// `None` quando não há `#table(` ou nenhuma célula `[...]`.
#[must_use]
pub fn parse_typst_table(code: &str) -> Option<TypstTable> {
    if !code.contains("#table(") {
        return None;
    }

    // Quantidade de colunas na assinatura columns:
    let cols = if let Some(col_idx) = code.find("columns:") {
        let rest = code[col_idx + 8..].trim_start();
        if let Some(open_paren) = rest.find('(') {
            if let Some(close_paren) = rest[open_paren..].find(')') {
                let inside = &rest[open_paren + 1..open_paren + close_paren];
                let count = inside.split(',').filter(|c| !c.trim().is_empty()).count();
                count.max(1)
            } else {
                3
            }
        } else {
            let num_str: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            num_str.parse::<usize>().unwrap_or(3).max(1)
        }
    } else {
        3
    };

    // Células delimitadas por [...], com aninhamento.
    let mut cells = Vec::new();
    let mut chars = code.char_indices().peekable();

    while let Some((idx, c)) = chars.next() {
        if c == '[' {
            let mut depth = 1;
            let start = idx + 1;
            let mut end = start;
            for (sub_idx, sub_c) in chars.by_ref() {
                if sub_c == '[' {
                    depth += 1;
                } else if sub_c == ']' {
                    depth -= 1;
                    if depth == 0 {
                        end = sub_idx;
                        break;
                    }
                }
            }
            if end >= start {
                let cell_raw = &code[start..end];
                let cell_clean = cell_raw.trim().trim_matches('*').trim_matches('_').trim();
                cells.push(cell_clean.to_string());
            }
        }
    }

    if cells.is_empty() {
        return None;
    }

    Some(TypstTable {
        columns: cols,
        cells,
    })
}

/// Tipo de um span inline do Typst.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TypstInlineKind {
    Plain,
    Bold,
    Math,
}

/// Span inline do Typst já interpretado; `Math` sai com os símbolos
/// traduzidos por [`format_math_symbols`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypstInlineSpan {
    pub text: String,
    pub kind: TypstInlineKind,
}

/// Interpreta inline do Typst: negrito `*...*` e matemática `$...$`.
/// Marcador sem fechamento na linha é texto literal.
#[must_use]
pub fn parse_typst_inline(text: &str) -> Vec<TypstInlineSpan> {
    let mut spans = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();

    let push_plain = |spans: &mut Vec<TypstInlineSpan>, current: &mut String| {
        if !current.is_empty() {
            spans.push(TypstInlineSpan {
                text: std::mem::take(current),
                kind: TypstInlineKind::Plain,
            });
        }
    };

    while let Some(c) = chars.next() {
        if c == '$' {
            if !chars.clone().any(|mc| mc == '$') {
                current.push('$');
                continue;
            }
            push_plain(&mut spans, &mut current);
            let mut math_content = String::new();
            while let Some(&mc) = chars.peek() {
                chars.next();
                if mc == '$' {
                    break;
                }
                math_content.push(mc);
            }
            spans.push(TypstInlineSpan {
                text: format_math_symbols(&math_content),
                kind: TypstInlineKind::Math,
            });
        } else if c == '*' {
            if !chars.clone().any(|bc| bc == '*') {
                current.push('*');
                continue;
            }
            push_plain(&mut spans, &mut current);
            let mut bold_content = String::new();
            while let Some(&bc) = chars.peek() {
                chars.next();
                if bc == '*' {
                    break;
                }
                bold_content.push(bc);
            }
            spans.push(TypstInlineSpan {
                text: bold_content,
                kind: TypstInlineKind::Bold,
            });
        } else {
            current.push(c);
        }
    }

    push_plain(&mut spans, &mut current);
    spans
}

// ---------------------------------------------------------------------------
// Markdown: spans inline
// ---------------------------------------------------------------------------

/// Tipo de um span inline de Markdown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InlineKind {
    Plain,
    Bold,
    Italic,
    BoldItalic,
    Code,
    WikiLink {
        target: String,
        alias: Option<String>,
    },
    Citation,
}

/// Span inline de Markdown já interpretado. Em `WikiLink`, `text` é o
/// texto de exibição (`🔗 <alias ou alvo>`); alvo e alias vão no `kind`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InlineSpan {
    pub text: String,
    pub kind: InlineKind,
}

fn plain_span(text: &str) -> InlineSpan {
    InlineSpan {
        text: text.to_string(),
        kind: InlineKind::Plain,
    }
}

/// Analisa spans inline em Markdown reconhecendo formatação
/// (**negrito**, *itálico*, `código`), wikilinks [[...]] e citações
/// @citekey em fronteira de citação.
#[must_use]
pub fn parse_inline_spans(line: &str) -> Vec<InlineSpan> {
    let mut spans = Vec::new();
    let mut i = 0;
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut plain_start = 0;

    while i < len {
        let slice = &line[i..];

        // 1. Wikilinks [[alvo|título]] ou [[alvo]]
        if slice.starts_with("[[") {
            if let Some(end) = line[i + 2..].find("]]") {
                if i > plain_start {
                    spans.push(plain_span(&line[plain_start..i]));
                }
                let link_content = &line[i + 2..i + 2 + end];
                let (target, alias, display) = if let Some(pipe) = link_content.find('|') {
                    (
                        link_content[..pipe].trim().to_string(),
                        Some(link_content[pipe + 1..].trim().to_string()),
                        format!("🔗 {}", link_content[pipe + 1..].trim()),
                    )
                } else {
                    (
                        link_content.trim().to_string(),
                        None,
                        format!("🔗 {}", link_content.trim()),
                    )
                };
                spans.push(InlineSpan {
                    text: display,
                    kind: InlineKind::WikiLink { target, alias },
                });
                i += 2 + end + 2;
                plain_start = i;
                continue;
            }
        }

        // 2. Citação acadêmica: @chave
        if slice.starts_with('@')
            && (i == 0
                || line[..i]
                    .ends_with(|c: char| c.is_whitespace() || c == '(' || c == '[' || c == '{'))
        {
            let after = &line[i..];
            let end = after
                .find(|c: char| {
                    c.is_whitespace() || c == ',' || c == '.' || c == ')' || c == ']' || c == ';'
                })
                .unwrap_or(after.len());
            if end > 1 {
                if i > plain_start {
                    spans.push(plain_span(&line[plain_start..i]));
                }
                spans.push(InlineSpan {
                    text: after[..end].to_string(),
                    kind: InlineKind::Citation,
                });
                i += end;
                plain_start = i;
                continue;
            }
        }

        // 3. Negrito e Itálico combinados: ***texto*** ou ___texto___
        if slice.starts_with("***") {
            if let Some(end) = line[i + 3..].find("***") {
                if end > 0 {
                    if i > plain_start {
                        spans.push(plain_span(&line[plain_start..i]));
                    }
                    spans.push(InlineSpan {
                        text: line[i + 3..i + 3 + end].to_string(),
                        kind: InlineKind::BoldItalic,
                    });
                    i += 3 + end + 3;
                    plain_start = i;
                    continue;
                }
            }
        } else if slice.starts_with("___") {
            if let Some(end) = line[i + 3..].find("___") {
                if end > 0 {
                    if i > plain_start {
                        spans.push(plain_span(&line[plain_start..i]));
                    }
                    spans.push(InlineSpan {
                        text: line[i + 3..i + 3 + end].to_string(),
                        kind: InlineKind::BoldItalic,
                    });
                    i += 3 + end + 3;
                    plain_start = i;
                    continue;
                }
            }
        }

        // 4. Negrito: **texto** ou __texto__
        if slice.starts_with("**") {
            if let Some(end) = line[i + 2..].find("**") {
                if end > 0 {
                    if i > plain_start {
                        spans.push(plain_span(&line[plain_start..i]));
                    }
                    spans.push(InlineSpan {
                        text: line[i + 2..i + 2 + end].to_string(),
                        kind: InlineKind::Bold,
                    });
                    i += 2 + end + 2;
                    plain_start = i;
                    continue;
                }
            }
        } else if slice.starts_with("__") {
            if let Some(end) = line[i + 2..].find("__") {
                if end > 0 {
                    if i > plain_start {
                        spans.push(plain_span(&line[plain_start..i]));
                    }
                    spans.push(InlineSpan {
                        text: line[i + 2..i + 2 + end].to_string(),
                        kind: InlineKind::Bold,
                    });
                    i += 2 + end + 2;
                    plain_start = i;
                    continue;
                }
            }
        }

        // 5. Código inline: `código`
        if slice.starts_with('`') {
            if let Some(end) = line[i + 1..].find('`') {
                if end > 0 {
                    if i > plain_start {
                        spans.push(plain_span(&line[plain_start..i]));
                    }
                    spans.push(InlineSpan {
                        text: line[i + 1..i + 1 + end].to_string(),
                        kind: InlineKind::Code,
                    });
                    i += 1 + end + 1;
                    plain_start = i;
                    continue;
                }
            }
        }

        // 6. Itálico: *texto* ou _texto_
        if slice.starts_with('*') {
            if let Some(end) = line[i + 1..].find('*') {
                if end > 0 && !line[i + 1..i + 1 + end].starts_with('*') {
                    if i > plain_start {
                        spans.push(plain_span(&line[plain_start..i]));
                    }
                    spans.push(InlineSpan {
                        text: line[i + 1..i + 1 + end].to_string(),
                        kind: InlineKind::Italic,
                    });
                    i += 1 + end + 1;
                    plain_start = i;
                    continue;
                }
            }
        } else if slice.starts_with('_') {
            let is_boundary = i == 0
                || line[..i].ends_with(|c: char| c.is_whitespace() || c.is_ascii_punctuation());
            if is_boundary {
                if let Some(end) = line[i + 1..].find('_') {
                    if end > 0 && !line[i + 1..i + 1 + end].starts_with('_') {
                        if i > plain_start {
                            spans.push(plain_span(&line[plain_start..i]));
                        }
                        spans.push(InlineSpan {
                            text: line[i + 1..i + 1 + end].to_string(),
                            kind: InlineKind::Italic,
                        });
                        i += 1 + end + 1;
                        plain_start = i;
                        continue;
                    }
                }
            }
        }

        let c = line[i..].chars().next().unwrap_or(' ');
        i += c.len_utf8();
    }

    if plain_start < len {
        spans.push(plain_span(&line[plain_start..]));
    }

    if spans.is_empty() {
        spans.push(plain_span(line));
    }

    spans
}
