# Especificação 20: Resolver Diretório Gravável no Android e Permitir Selecionar Subpasta ao Salvar

- **ID do Ticket:** #20
- **Status:** Concluído (DD-TDD Fase 9)
- **Autora:** Lumen
- **Alinhamento:** GOST 3.0.0 (Rust)

## 1. Contexto & Motivação
No ambiente Android APK, o diretório de execução padrão da aplicação é a raiz `/` do sistema de arquivos ou caminhos restritos, onde gravações relativas como `PathBuf::from("notes")` falham com erro de permissão (`Permission denied - os error 13`). Quando uma nova nota era salva no modal, os erros de I/O eram descartados com `let _ =`, fazendo com que a nota não fosse salva e a usuária não recebesse feedback.

Adicionalmente, o cofre do Mandu suporta organização hierárquica por pastas e subpastas, mas o `SaveAsModal` só continha um campo para o nome do arquivo, e o método `scan_vault` lia apenas arquivos no nível raiz do cofre.

## 2. Requisitos Técnicos

### 2.1 Resolução Canônica do Cofre Padrão
- Criar a função `resolve_default_vault_path() -> PathBuf`:
  1. Variável de ambiente `MANDU_VAULT`, se presente.
  2. Diretório de armazenamento interno da aplicação Android: `/data/data/in.twolp.mandu/files/notes` ou `/data/user/0/in.twolp.mandu/files/notes`.
  3. Variável `HOME` do usuário: `$HOME/notes` ou `$HOME/.local/share/mandu/notes`.
  4. Fallback relativo: `./notes`.
- Ao inicializar ou alterar o cofre, garantir a criação do diretório recursivamente (`fs::create_dir_all`). Em caso de falha de permissão, registrar o erro explicitamente na barra de status.

### 2.2 Tratamento de Erros de Salvamento
- No `SaveAsModal` e em `save_or_prompt`, capturar explicitamente o retorno de `create_note_with_content` e `save_current_note`.
- Em caso de falha de I/O, manter o modal aberto ou registrar na barra de status `Erro ao salvar: {detalhes}`, sem descartar erros com `let _ =`.

### 2.3 Suporte a Pastas e Subpastas no Cofre
1. **Varredura Recursiva (`scan_vault`):**
   - Varrer recursivamente o diretório do cofre em busca de arquivos `.md`.
   - Preservar o caminho relativo à raiz do cofre (`relative_path`, ex.: `trabalho/projeto.md`), exibindo pastas na lista do cofre.
2. **Listagem de Subpastas Disponíveis (`available_subfolders`):**
   - Retornar a lista ordenada de pastas existentes dentro do cofre para preenchimento rápido.
3. **Modal de Salvamento com Destino de Pasta:**
   - Adicionar campo de pasta/subpasta (`folder`) no `SaveAsModal`.
   - Adicionar chips/opções com as pastas existentes no cofre.
   - Criar a pasta de destino automaticamente via `fs::create_dir_all` antes de salvar.

## 3. Critérios de Aceitação
1. Testes unitários cobrindo:
   - Resolução de caminho gravável com fallback.
   - Criação e salvamento de notas em subpastas aninhadas.
   - Varredura recursiva de notas em subdiretórios com caminhos relativos corretos.
   - Listagem de subpastas disponíveis no cofre.
   - Captura e propagação de erro de salvamento na barra de status.
2. `cargo test`, `cargo fmt --check` e `cargo clippy --all-targets -- -D warnings` sem advertências.

## 4. Laudo de Fechamento (Fase 9)
- Diretório de cofre no Android resolvido com fallback resiliente.
- Salvamento em subpastas aninhadas validado com sugestão de chips no modal.
- 60 testes de regressão e mutação aprovados.
