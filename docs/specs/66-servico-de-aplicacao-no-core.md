# Spec #66 — Serviço de aplicação do core sai do TuiApp

- **Ticket:** `#68` (Core x UI: extrair serviço de aplicação do TuiApp).
- **Origem:** DISC-004 / decisões da Lumen em 2026-12-13.
- **Autorização:** expressa da Lumen em 2026-12-13 para resolver os
  tickets pendentes dos repos, com merge autorizado nesta frente.

## Problema

`crates/mandu-tui/src/app.rs` acumulava domínio: `new_with_vault`
varria e indexava o vault e extraía referências;
`save_current_note_to` concentrava a política de salvamento e
reindexação; `update_search_results`/`update_citation_results` tinham
a regra de filtro; `go_to_link_under_cursor` resolvia wikilink;
`export_pdf` decidia o fluxo de exportação. Segunda interface
reimplementaria cada regra.

## Escopo fechado — o que entra

Novo módulo `mandu_core::service`, o serviço de aplicação que as
interfaces chamam:

1. **Varredura e indexação:** `scan_vault(vault_path) -> Vec<Note>`
   (vazio fora de diretório), `index_note`/`index_notes` (nota +
   referência enxuta pelos diretórios configurados) sobre o `ManduDb`.
2. **Política de salvamento de nota:** `prepare_note_save(content,
   timestamp)` — é a política única do core (frontmatter sempre,
   `modified`, LF; hoje `Linter::apply_save_hooks`) — e
   `reindex_saved_note(db, path, saved_content) -> Note`, que parseia
   e reindexa devolvendo a nota para a interface atualizar contadores.
3. **Busca e citações:** `filter_search_items(items, query)` e
   `filter_citation_references(refs, query, allowed, filter)` com a
   regra atual (fuzzy do core; citações com filtro de coleções e busca
   por citekey/título), devolvendo subconjuntos ordenados.
4. **Links:** `target_under_cursor(lines, cursor, full_text)` (linha
   do cursor, com recuo para o texto inteiro) e `resolve_link(db,
   target, vault) -> Option<PathBuf>` / `peek_link(...)`, sobre o
   `peek` do core.
5. **Exportação:** `export_note_pdf(path) -> Result<PathBuf, String>`
   sobre o `PreviewEngine`, com a mensagem de erro já formatada para a
   barra de status.

A TUI passa a delegar: `new_with_vault`, salvamento, busca, citações,
navegação por link/peek e exportação chamam o serviço. Estado de tela,
teclas, casca de editores e a regra de conflito (#56) continuam na TUI
— são interface e sessão, não domínio. Comportamento idêntico; os
testes atuais da TUI são a rede.

## Fora de escopo

- Mover a máquina do picker (#83) ou os estados de modal: já são core
  ou estado de tela.
- Aplicar o serviço em GUI/mobile/server neste ticket: o serviço é a
  fronteira que elas passam a poder consumir; a TUI é a prova.

## Aceite

- Testes novos do core para o serviço (busca, filtro de citações,
  alvo sob cursor, política de salvamento) escritos antes.
- Suítes atuais da TUI verdes sem alteração (salvo o que o #83 já
  mexeu); core verde; fmt e clippy limpos.
