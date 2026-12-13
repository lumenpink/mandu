# Spec Ticket #1: Inicializar Repositório mandu-server Desacoplado com Axum

## 1. Contexto e Motivação
O repositório `mandu` original continha múltiplos alvos em monorepo. Para maximizar desempenho de compilação, isolamento e facilitar deploys de serviços em contêineres e na infraestrutura 2lp, a API REST e o motor de sincronização em Axum passam a residir no repositório `mandu-server`.

## 2. Escopo da Solução
- Configurar crate autônomo com dependência em `mandu-core` (compatível com Gambi e compilação cruzada).
- Eliminar dependências não utilizadas (`async-trait`).
- Suporte a rotas de health-check (`/health`), configuração (`/api/v1/config`), árvore de notas (`/api/v1/tree`) e CRUD via Axum 0.8.
- Configurar workflow CI/CD para compilação multi-alvo (`linux-amd64`, `linux-arm64`, `windows-amd64`) e publicação na Banca.
- 100% de conformidade com GOST v2.0 (Lilya profile) e Gosplan hooks.

## 3. Critérios de Aceitação
- `cargo fmt -- --check`: Formatação aprovada.
- `cargo clippy --all-targets -- -D warnings`: Zero advertências.
- `cargo test --all-targets`: Todos os testes de integração e rotas aprovados.
- `cccp check --strict`: Auditoria de conformidade GOST 100%.

## 4. Laudo Técnico de Conclusão (Fase 8)
- Todos os 5 testes de integração, rotas e mutação aprovados em `server_api_test.rs`.
- Clippy e fmt estritamente limpos.
- Auditoria CCCP estrita com 100% de conformidade GOST v2.0.
