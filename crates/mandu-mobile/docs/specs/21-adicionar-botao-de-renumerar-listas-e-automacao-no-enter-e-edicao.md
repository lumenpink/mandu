# Especificação 21: Adicionar Botão de Renumerar Listas e Automação no Enter e Edição

- **ID do Ticket:** #21
- **Status:** Concluído (DD-TDD Fase 9)
- **Autora:** Lumen
- **Alinhamento:** GOST 3.0.0 (Rust)

## 1. Contexto & Motivação
No `mandu-mobile`, a barra de atalhos rápidos (`QuickToolbar`) possuía um botão com texto críptico `"1. 2. 3."`, pouco evidente para a usuária. Além disso, ao digitar no editor móvel (`NoteEditor`), a inserção de quebras de linha (`Enter`) não dava continuidade automática a listas ordenadas (`1. `, `2. `), desordenadas (`- `) ou checklists (`- [ ] `), nem realizava a renumeração contínua e dinâmica quando linhas eram adicionadas ou removidas no meio de uma lista numerada existente, comportamento este já consolidado e esperado no `mandu-tui`.

## 2. Requisitos Técnicos

### 2.1 Botão de Reorganização e Renumeração na Barra de Ferramentas
- Atualizar a barra rápida (`src/components/toolbar.rs`) para exibir de forma clara e acessível a ação de renumerar listas:
  - Rótulo visível: `"🔢 Renumerar"` (ou `"123 Renumerar"`).
  - Título/Tooltip acessível: `"Organizar e Renumerar Listas"`.
  - Ação: `"reorder_list"`.
- No estado móvel (`src/state.rs`), ao acionar `"reorder_list"`:
  - Aplicar `reorder_all_ordered_lists` em todo o buffer ativo.
  - Atualizar a barra de status com feedback claro: `"✓ Listas renumeradas"`.
  - Marcar `is_dirty = true`.

### 2.2 Automação Inteligente de Listas no Editor (`editor_lists.rs`)
Implementar a função pura `process_smart_list_input(old_text: &str, new_text: &str) -> String`:
1. **Continuação Inteligente no Enter (Adição de Quebra de Linha):**
   - Quando o texto recebe uma nova quebra de linha `\n` após uma linha de lista:
     - Se a linha anterior possuía apenas o prefixo de lista sem conteúdo adicional (ex.: `"1. "` ou `"- "` ou `"- [ ] "`):
       - Cancela a lista: limpa o marcador vazio da linha anterior e quebra a linha sem prefixo.
       - Se for lista ordenada, renumera eventuais itens ordenados contíguos subsequentes iniciando em 1.
     - Se a linha anterior possuía conteúdo após o marcador:
       - Para lista ordenada (`N. `): gera a nova linha com o próximo número sequencial (`(N+1). `) e renumera os itens ordenados subsequentes a partir de `N+2`.
       - Para lista desordenada (`- `): propaga o bullet e indentação na nova linha.
       - Para checklist (`- [ ] `): propaga a checklist desmarcada (`- [ ] `) na nova linha.
2. **Renumeração Dinâmica ao Remover ou Adicionar Linhas:**
   - Quando linhas são removidas ou coladas contendo itens de listas ordenadas, garantir a consistência das sequências de listas ordenadas sem quebrar formatação ou linhas de código.
3. **Integração no Editor Dioxus (`NoteEditor`):**
   - Conectar o pipeline no evento de alteração/input do textarea, garantindo fluidez tanto em teclados físicos quanto em teclados virtuais/IME no Android.

## 3. Critérios de Aceitação
1. Botão de renumerar na barra de ferramentas acessível e com rótulo descritivo `"🔢 Renumerar"`.
2. Testes unitários cobrindo:
   - Continuação automática ao inserir Enter em itens com conteúdo (`1. A` -> `2. `).
   - Cancelamento ao inserir Enter em item vazio (`1. ` -> cancela e limpa).
   - Renumeração sequencial das linhas subsequentes no meio de uma lista.
   - Renumeração automática ao remover ou alterar itens de listas ordenadas.
   - Preservação intacta de blocos de código e texto não relacionado a listas.
3. `cargo test`, `cargo fmt --check` e `cargo clippy --all-targets -- -D warnings` sem advertências.

## 4. Laudo de Fechamento (Fase 9)
- Botão "🔢 Renumerar" integrado na toolbar rápida com título acessível.
- Automação inteligente no editor (`process_smart_list_input`) com detecção de quebra via sufixo comum e suporte a listas ordenadas, checklists e bullets.
- Preservação de quebras de linha em branco através de decomposição por `split('\n')`.
- 64 testes automatizados aprovados no Quality Gate nativo.
