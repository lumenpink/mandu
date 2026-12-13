# Especificação Técnica — Ticket #11

## feat(mobile): modal de salvamento ao salvar sem nota ativa

### 1. Objetivo
Garantir que a usuária nunca perca anotações ao iniciar o Mandu Mobile sem uma nota selecionada. Ao clicar em "Salvar", em vez de uma falha silenciosa ignorada, a aplicação deve abrir um modal intuitivo para nomear a nova nota e persisti-la no cofre.

### 2. Causa Raiz
1. O método `save_current_note()` em `src/state.rs` retorna `Err("Nenhuma nota aberta")` quando `active_note.is_none()`.
2. Em `src/app.rs`, a ação do botão "Salvar" executava `let _ = state.write().save_current_note();`, descartando sumariamente o erro e mantendo o buffer sujo sem qualquer feedback visual ou mecanismo de persistência.

### 3. Mudanças Previstas
1. **Estado (`src/state.rs`)**:
   - Adicionar o campo `pub show_save_as_modal: bool` no `MobileState`.
   - Implementar `pub fn save_or_prompt(&mut self) -> bool`:
     - Se `self.active_note.is_some()`, executa `self.save_current_note()` e retorna `true`.
     - Se `self.active_note.is_none()`, seta `self.show_save_as_modal = true` e retorna `false`.
   - Implementar `pub fn create_note_with_content(&mut self, title: &str, content: &str) -> Result<(), String>`:
     - Persiste o conteúdo no cofre em `<vault_path>/<title>.md`.
     - Atualiza a lista de notas via `scan_vault()`.
     - Seleciona a nota recém-criada como `active_note`.
     - Reseta `is_dirty = false` e `show_save_as_modal = false`.
   - Adicionar função helper `suggested_title(&self) -> String` extraindo título do primeiro `# Heading` do buffer ou `sem_titulo`.
2. **Interface (`src/app.rs`)**:
   - Atualizar botão "Salvar" para invocar `state.write().save_or_prompt()`.
   - Adicionar componente/modal de diálogo quando `show_save_as_modal` estiver ativo, contendo:
     - Título modal "Salvar Nota".
     - Input de texto preenchido com a sugestão de título.
     - Botão "Cancelar" (fecha modal).
     - Botão "Salvar" (executa criação e fecha modal).
3. **Decisões de Arquitetura (Natasha)**:
   - Evitar criação de arquivos automáticos sem consentimento do nome pelo usuário (não gerar arquivos temporários opacos).
   - O fluxo `save_or_prompt` unifica o ponto de entrada de salvamento garantindo determinismo: uma nota com nome já salvo vai direto para o disco; um buffer solto sempre ganha identidade formal.
4. **Testes Unitários e Mutação**:
   - Testar `save_or_prompt` com e sem nota ativa.
   - Testar `create_note_with_content` e integridade do arquivo salvo.
   - Adicionar teste de mutação em `tests/mobile_mutation_edge_cases_test.rs`.

### 5. Decisões de Refactor e Arquitetura (Natasha)
1. **Componente Desacoplado `SaveAsModal`**:
   - O modal foi criado como componente independente em `src/components/save_modal.rs` e exposto via `src/components/mod.rs`. Isso isola a árvore de renderização do modal da lógica principal de navegação do app, permitindo testes isolados de layout.
2. **Normalização de Final de Linha POSIX**:
   - `create_note_with_content` força terminação POSIX newline `\n` ao salvar em disco, garantindo interoperabilidade perfeita com git e o ecossistema CLI/TUI do Mandu.

### 6. Laudo de Resolução (Fase 9)
- Status: Concluído e aprovado no Quality Gate (Fase 8).
- Implementado fluxo `save_or_prompt` e modal `SaveAsModal` desacoplado, garantindo persistência imediata com nome definido pelo usuário ao salvar sem nota aberta prévia.


