# Spec #63 — Parsing de blocos sai da TUI para o core

- **Ticket:** `#69` (Core x UI: parsing de blocos sai de blocks.rs para o core).
- **Origem:** DISC-004 / decisões da Lumen em 2026-12-13. Autorização
  expressa da Lumen em 2026-12-13 para resolver os tickets pendentes dos
  repos, com merge autorizado nesta frente.

## Problema

`crates/mandu-tui/src/blocks.rs` mistura renderização ratatui com parsing
de domínio: quebra de tabelas CSV/TSV/pipe, interpretação de `#table(...)`
e de spans inline do Typst, tradução de símbolos matemáticos e parsing de
spans inline de Markdown. Uma segunda interface reimplementaria o parsing
e divergiria.

## Escopo fechado — o que entra

Novo módulo `mandu_core::blocks`, sem dependência de ratatui, devolvendo
estruturas de domínio:

1. `parse_table(raw_body) -> TableData`: filtra linhas vazias e diretivas
   `%%`, quebra cada linha em células por TAB, vírgula ou pipe (nesta
   ordem de precedência, como hoje), devolve `rows: Vec<Vec<String>>` e
   `columns()`.
2. `parse_typst_table(code) -> Option<TypstTable>`: extrai `columns:` e as
   células `[...]` (com aninhamento) de `#table(...)`, limpa marcadores
   `*`/`_`, devolve `columns` + `cells` e `to_tsv()` para reuso.
3. `parse_typst_inline(text) -> Vec<TypstInlineSpan>`: spans `Plain`,
   `Bold` (`*...*`) e `Math` (`$...$`, texto já traduzido por
   `format_math_symbols`); marcador sem fechamento é texto literal.
4. `format_math_symbols(formula) -> String`: tradução atual, verbatim.
5. `parse_inline_spans(line) -> Vec<InlineSpan>`: spans de Markdown com
   `kind` em `Plain | Bold | Italic | BoldItalic | Code | WikiLink | Citation`,
   mesma varredura e mesmas regras de fronteira de hoje. `WikiLink` carrega
   `target` e `alias`; o `text` é o texto de exibição atual (`🔗 ...`).

A TUI passa a só pintar: `render_table_block`, `render_typst_preview` e
`parse_inline_spans` (fachada compatível em `mandu-tui::blocks`) consomem
as estruturas do core e aplicam os estilos atuais, sem mudar saída.

## Fora de escopo

- Mover os renderizadores de cartão (pedigree, chem, lirica, wireframe,
  sequence, graph, link card, code box): eles já consomem texto bruto e
  pintam; o parsing de domínio deles é o item 1–5 acima.
- Qualquer mudança visual ou de comportamento.

## Aceite

- Testes novos do core cobrem os cinco parsers (vermelhos antes da
  implementação).
- Testes atuais da TUI (`tui_blocks_test`, `tui_usability_improvements_test`)
  verdes sem alteração.
- `cargo fmt` e `cargo clippy --all-targets -- -D warnings` limpos.
