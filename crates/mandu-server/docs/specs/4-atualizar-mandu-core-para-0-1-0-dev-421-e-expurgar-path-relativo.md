# Spec 4: Atualizar Mandu-Core para 0.1.0-dev.421 e Expurgar Path Relativo

## Contexto e Motivação
Em containers de CI do Forgejo (`/workspace/lumen/<repo>`), repositórios irmãos não estão presentes no disco. O apontamento `path = "../mandu/crates/mandu-core"` em `Cargo.toml` causa quebra de build imediata na esteira automatizada.

A versão canônica de `mandu-core` contendo as rotas e tipos de referência foi publicada sob a versão `0.1.0-dev.421` no sparse registry `gambi`.

## Árvore de Decisão
- **Alternativa A (Descartada):** Clonar repositório `mandu` em step prévio da CI.
  - *Problema:* Acoplamento desnecessário e lentidão na esteira.
- **Alternativa B (Descartada):** Submódulo Git para `mandu`.
  - *Problema:* Dificulta gestão de branches e histórico para Natasha.
- **Alternativa Escolhida:** Consumir diretamente a crate publicada no registry `gambi` (`mandu-core = { version = "=0.1.0-dev.421", registry = "gambi", default-features = true }`), expurgando qualquer referência a paths locais.

## Plano de Execução
1. Atualizar `Cargo.toml` para utilizar a versão canônica do registry `gambi`.
2. Atualizar `Cargo.lock` e validar compilação (`cargo check`, `cargo test`).
3. Validar qualidade de código (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`).

## Laudo de Validação
- Compilação validada contra sparse registry gambi sem diretórios locais.
- Execução de testes de integração e API concluída com 100% de sucesso (9 testes aprovados).
- Formatação e linters (`cargo fmt`, `cargo clippy`) aprovados sem advertências.
- Ciclo DD-TDD finalizado e pronto para integracao no branch principal.
