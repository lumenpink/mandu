# Especificação Técnica — Ticket #14

## feat(vault): seletor e alternador de cofre no drawer

### 1. Objetivo
Permitir que a usuária visualize o caminho do cofre ativo no aplicativo móvel e consiga alternar para outro diretório de cofre em tempo real através da gaveta (`VaultDrawer`).

### 2. Causa Raiz
1. O caminho do cofre (`vault_path`) em `src/state.rs` era fixado na inicialização e não disponibilizava API para atualização dinâmica com reescaneamento de notas.
2. O componente `VaultDrawer` em `src/components/vault.rs` não exibia o diretório do cofre ativo nem possuía campo ou botão para definir um novo caminho.

### 3. Mudanças Previstas
1. **Estado (`src/state.rs`)**:
   - Implementar método `pub fn set_vault_path<P: Into<PathBuf>>(&mut self, path: P) -> Result<(), String>`.
   - Criar o diretório se não existir (`fs::create_dir_all`).
   - Limpar o estado anterior (`self.notes.clear()`, `self.active_note = None`, `self.buffer.clear()`, `self.is_dirty = false`).
   - Atualizar `self.vault_path` e invocar `self.scan_vault()`.
   - Atualizar `self.status` com mensagem de confirmação.
2. **Gaveta de Cofre (`src/components/vault.rs`)**:
   - Adicionar propriedade `on_change_vault: EventHandler<PathBuf>` a `VaultDrawerProps`.
   - Renderizar cabeçalho com exibição do caminho do cofre ativo e controle com input e botão "Trocar Cofre".
3. **App (`src/app.rs`)**:
   - Conectar o evento `on_change_vault` ao método `state.write().set_vault_path(path)`.
4. **Decisões de Arquitetura (Natasha)**:
   - Alternar de cofre reinicia o buffer e o `is_dirty` de forma segura após o reescaneamento, impedindo que notas de cofres diferentes se misturem ou sejam salvas em caminhos incorretos.
5. **Testes Unitários e Mutação**:
   - Testar em `tests/mobile_components_test.rs` alternância de cofre com notas distintas.
   - Adicionar testes de mutação em `tests/mobile_mutation_edge_cases_test.rs`.

### 6. Decisões de Refactor e Arquitetura (Natasha)
1. **Limpeza Transacional de Buffer**:
   - Ao trocar de cofre via `set_vault_path`, o buffer de texto e a nota ativa anterior são zerados antes do novo scan (`self.active_note = None`, `self.buffer.clear()`, `self.is_dirty = false`). Isso impede que resquícios de texto não salvos de um cofre sejam salvos inadvertidamente no cofre recém-aberto.
2. **Criação Automática Idempotente**:
   - `fs::create_dir_all` garante que o usuário possa apontar para um novo subdiretório sem exigir criação manual no gerenciador de arquivos do Android.

### 7. Laudo de Resolução (Fase 9)
- Status: Concluído e aprovado no Quality Gate (Fase 8).
- Implementado método `set_vault_path` no `MobileState` com criação de diretórios e reescaneamento isolado, integrado à interface do `VaultDrawer` com exibição de caminho e botão de troca.


