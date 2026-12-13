//! Spec #63 (#69): parsing de blocos no mandu-core — tabelas, Typst,
//! símbolos matemáticos e spans inline de Markdown sem ratatui.

use mandu_core::blocks::{
    format_math_symbols, parse_inline_spans, parse_table, parse_typst_inline, parse_typst_table,
    InlineKind, TypstInlineKind,
};

#[test]
fn table_csv_tsv_pipe_e_diretivas() {
    let csv = parse_table("Nome,Idade\nAna,30\nBeto,25");
    assert_eq!(csv.rows.len(), 3);
    assert_eq!(csv.rows[0], vec!["Nome".to_string(), "Idade".to_string()]);
    assert_eq!(csv.columns(), 2);

    let tsv = parse_table("A\tB\n1\t2");
    assert_eq!(tsv.rows[1], vec!["1".to_string(), "2".to_string()]);

    let pipe = parse_table("| A | B |\n| 1 | 2 |");
    assert_eq!(pipe.rows[0], vec!["A".to_string(), "B".to_string()]);
    assert_eq!(pipe.rows[1], vec!["1".to_string(), "2".to_string()]);

    // Diretivas %% e linhas vazias não viram linhas da tabela.
    let com_diretiva = parse_table("%% caption = X\n\nA,B\n");
    assert_eq!(com_diretiva.rows.len(), 1);

    assert!(parse_table("").rows.is_empty());
    assert!(parse_table("%% só diretiva").rows.is_empty());
}

#[test]
fn typst_table_colunas_e_celulas() {
    let code = "#table(columns: (1fr, 2fr), [*Nome*], [Idade], [Ana], [30])";
    let table = parse_typst_table(code).expect("tabela typst");
    assert_eq!(table.columns, 2);
    assert_eq!(table.cells, vec!["Nome", "Idade", "Ana", "30"]);
    assert_eq!(table.to_tsv(), "Nome\tIdade\nAna\t30");

    let numerica = parse_typst_table("#table(columns: 3, [a], [b], [c])").expect("numérica");
    assert_eq!(numerica.columns, 3);

    // Sem #table( não é tabela; sem células também não.
    assert!(parse_typst_table("texto comum").is_none());
    assert!(parse_typst_table("#table(columns: 2)").is_none());
}

#[test]
fn typst_inline_negrito_math_e_literal() {
    let spans = parse_typst_inline("antes *forte* e $alpha + pi$ depois");
    let kinds: Vec<TypstInlineKind> = spans.iter().map(|s| s.kind).collect();
    assert_eq!(
        kinds,
        vec![
            TypstInlineKind::Plain,
            TypstInlineKind::Bold,
            TypstInlineKind::Plain,
            TypstInlineKind::Math,
            TypstInlineKind::Plain,
        ]
    );
    assert_eq!(spans[1].text, "forte");
    // Math já sai com símbolos traduzidos.
    assert_eq!(spans[3].text, "α + π");

    // Marcador sem fechamento é texto literal.
    let aberto = parse_typst_inline("custa $5 e *solto");
    assert!(aberto.iter().all(|s| s.kind == TypstInlineKind::Plain));
    let texto: String = aberto.iter().map(|s| s.text.as_str()).collect();
    assert_eq!(texto, "custa $5 e *solto");
}

#[test]
fn math_symbols_traducao_atual() {
    assert_eq!(
        format_math_symbols("sqrt(alpha) != pi times 2"),
        "√(α) ≠ π × 2"
    );
    assert_eq!(
        format_math_symbols("log_2 x <= log_10 y"),
        "log₂ x ≤ log₁₀ y"
    );
    assert_eq!(format_math_symbols("a -> b => c >= d"), "a → b ⇒ c ≥ d");
}

#[test]
fn inline_spans_markdown_tipos() {
    let spans = parse_inline_spans("Texto com **negrito** e *itálico* e `código` aqui");
    let kinds: Vec<InlineKind> = spans.iter().map(|s| s.kind.clone()).collect();
    assert!(kinds.contains(&InlineKind::Bold));
    assert!(kinds.contains(&InlineKind::Italic));
    assert!(kinds.contains(&InlineKind::Code));
    let negrito = spans
        .iter()
        .find(|s| s.kind == InlineKind::Bold)
        .expect("span de negrito");
    assert_eq!(negrito.text, "negrito");

    let forte = parse_inline_spans("***forte e itálico***");
    assert_eq!(forte.len(), 1);
    assert_eq!(forte[0].kind, InlineKind::BoldItalic);
    assert_eq!(forte[0].text, "forte e itálico");

    let underscore = parse_inline_spans("Teste __negrito__ fim");
    assert!(underscore.iter().any(|s| s.kind == InlineKind::Bold));
}

#[test]
fn inline_spans_wikilink_e_citacao() {
    let spans = parse_inline_spans("Ver [[Nota Alvo|apelido]] e @silva2024 aqui");
    let link = spans
        .iter()
        .find(|s| matches!(s.kind, InlineKind::WikiLink { .. }))
        .expect("wikilink");
    match &link.kind {
        InlineKind::WikiLink { target, alias } => {
            assert_eq!(target, "Nota Alvo");
            assert_eq!(alias.as_deref(), Some("apelido"));
        }
        _ => unreachable!(),
    }
    assert_eq!(link.text, "🔗 apelido");

    let cit = spans
        .iter()
        .find(|s| s.kind == InlineKind::Citation)
        .expect("citação");
    assert_eq!(cit.text, "@silva2024");

    // E-mail não é citação: @ sem fronteira de citação fica no texto comum.
    let email = parse_inline_spans("fale com ana@exemplo.com hoje");
    assert!(email.iter().all(|s| s.kind == InlineKind::Plain));

    // Linha sem marcação: um único span Plain com o texto inteiro.
    let plain = parse_inline_spans("só texto");
    assert_eq!(plain.len(), 1);
    assert_eq!(plain[0].kind, InlineKind::Plain);
    assert_eq!(plain[0].text, "só texto");
}
