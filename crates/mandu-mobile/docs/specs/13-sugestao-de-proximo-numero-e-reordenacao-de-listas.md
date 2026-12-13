# Especificação Técnica — Ticket #13

## feat(editor): sugestao de proximo numero e reordenacao de listas

### 1. Objetivo
Implementar na edição móvel do Mandu suporte inteligente para listas ordenadas (numeradas):
1. Reordenação contígua automática de itens de lista numerada preservando indentação e conteúdo (`1., 2., 3., ...`).
2. Sugestão e continuação automática do próximo número de lista e encerramento em item vazio.
3. Botões de ação dedicados na barra rápida (`QuickToolbar`): inserção de lista numerada (`1.`) e reordenação instantânea (`1. 2. 3.`).

### 2. Causa Raiz
1. O componente `NoteEditor` utilizava apenas um `<textarea>` padrão sem lógica de análise léxica de prefixos de listas Markdown.
2. A barra `QuickToolbar` continha atalhos para tarefas (`- [ ]`), cabeçalho (`#`), etc., mas não continha atalho para listas numeradas nem função para corrigir sequências desordenadas (ex: coladas de fontes externas ou editadas manualmente fora de ordem).

### 3. Mudanças Previstas
1. **Módulo de Listas (`src/editor_lists.rs`)**:
   - `ListKind`: enum identificando `Ordered(usize)`, `Unordered(char)`, `Checklist(char)`.
   - `ListPrefixInfo`: struct com `indent`, `kind`, `marker_len`.
   - `parse_list_prefix(line: &str) -> Option<ListPrefixInfo>`: parser determinístico sem regex.
   - `renumber_ordered_list(lines: &mut [String], start_row: usize, expected_indent: &str, next_seq: usize)`: reordena bloco contíguo a partir de um índice.
   - `reorder_all_ordered_lists(text: &str) -> String`: varre todo o documento e renumera sequencialmente todos os blocos de listas ordenadas independentes, respeitando diferentes níveis de indentação.
   - `continue_smart_list(text: &str) -> String`: calcula inserção de nova linha com auto-incremento de numeração ou cancelamento se item estiver vazio.
2. **Barra Rápida (`src/components/toolbar.rs`)**:
   - Adicionar ações `("1.", "ordered_list", "Lista Numerada")` e `("1. 2. 3.", "reorder_list", "Reordenar Listas")`.
3. **Estado Móvel (`src/state.rs`)**:
   - Suporte às ações `ordered_list` e `reorder_list` em `apply_toolbar_action`.
4. **Decisões de Arquitetura (Natasha)**:
   - Parser determinístico baseado em varredura de caracteres puros (`take_while`), alinhado com o motor do `mandu-tui` (`crates/mandu-tui/src/editor.rs`). Isso garante custo O(N) e zero alocações supérfluas.
5. **Testes Unitários e Mutação**:
   - Testar detecção de prefixos, reordenação de listas simples e aninhadas (com tabs e espaços).
   - Testar ação de toolbar `reorder_list`.
   - Testar mutantes em `tests/mobile_mutation_edge_cases_test.rs`.

### 6. Decisões de Refactor e Arquitetura (Natasha)
1. **Varredura Retrospectiva Consciente de Indentação (Lookback)**:
   - Para suportar listas com sublistas aninhadas (ex: item A com subitens A1, A2 e posterior item B no nível raiz), o algoritmo de reordenação busca retrospectivamente o item predecessor de mesma indentação exata, interrompendo se encontrar uma linha não vazia de indentação menor ou igual. Isso evita reiniciar contadores indevidamente quando há sublistas.
2. **Isolamento em `src/editor_lists.rs`**:
   - O algoritmo é 100% puro, sem efeitos colaterais de I/O ou dependência direta de Dioxus. Pode ser testado e reutilizado em qualquer camada de UI ou CLI.

### 7. Laudo de Resolução (Fase 9)
- Status: Concluído e aprovado no Quality Gate (Fase 8).
- Implementado `src/editor_lists.rs` com detecção pura de prefixos de listas (`parse_list_prefix`), algoritmo de lookback para reordenação de listas contíguas e aninhadas (`reorder_all_ordered_lists`) e atalhos na `QuickToolbar`.


