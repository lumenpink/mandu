# Spec 26: Atualizar Joaju para 0.2.0-dev.139 e Expurgar Paths Relativos

## Contexto e Motivação
Na esteira da execução de CI no runner Forgejo, os jobs executam em containers Docker isolados (`/workspace/lumen/<repo>`). Os repositórios irmãos `joaju` e `mandu` não existem no container do `mandu-mobile`.
A presença de `path = "../joaju"` e `path = "../mandu/crates/mandu-core"` em `Cargo.toml` faz com que o `cargo` falhe imediatamente ao inspecionar o manifesto local em ambiente isolado antes de consultar o registry `gambi`.

Adicionalmente, as versões oficiais contendo `ReferenceSource` e suporte ao diretório customizado de referências foram publicadas no registry `gambi`:
- `joaju` v0.2.0-dev.139
- `mandu-core` v0.1.0-dev.421

## Árvore de Decisão
- **Alternativa A (Descartada):** Clonar `joaju` e `mandu` no workflow da CI do `mandu-mobile`.
  - *Problema:* Aumenta complexidade do pipeline, cria acoplamento entre repositórios e mascara problemas de empacotamento das crates publicadas.
- **Alternativa B (Descartada):** Vendoring do código fonte em subpastas.
  - *Problema:* Código duplicado, risco de divergência e manutenção custosa para Natasha.
- **Alternativa Escolhida:** Consumir exclusivamente as versões canônicas disponibilizadas no sparse registry `gambi` (`joaju = "=0.2.0-dev.139"`, `mandu-core = "=0.1.0-dev.421"`), sem qualquer `path` relativo local.

## Plano de Execução
1. Atualizar `Cargo.toml` para consumir `joaju` e `mandu-core` diretamente do registry `gambi`.
2. Atualizar `Cargo.lock` contra o sparse registry `gambi`.
3. Validar compilação e suíte completa de testes (`cargo test`).
4. Incluir metadados de content-type e cache-control no upload de APK no workflow da CI.

## Laudo de Validação
- Compilação validada com sucesso contra o sparse registry gambi sem diretórios locais.
- Execução de 72 testes unitários e de integração concluída com 100% de sucesso.
- Formatação e linters (`cargo fmt`, `cargo clippy`) aprovados sem advertências.
