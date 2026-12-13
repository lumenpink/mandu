# Spec Ticket #1: Inicializar Repositório mandu-mobile Desacoplado com Dioxus Mobile

## 1. Contexto e Motivação
Para acelerar o ciclo de compilação do Mandu, evitar o arrasto desnecessário de bibliotecas desktop/GTK no aplicativo Android e manter a pureza arquitetural da norma GOST, o cliente mobile Dioxus 0.7 reside agora no repositório dedicado `mandu-mobile`.

## 2. Escopo da Solução
- Configurar crate autônomo com dependência em `mandu-core` (compatível com Gambi e compilação cruzada Android).
- Isolar features do Dioxus sem ativar desktop por padrão, permitindo compilação ágil no host e empacotamento Android.
- Suporte a Fastlane metadata, script canônico `scripts/package-apk.sh` e testes de empacotamento.
- Configurar workflow CI/CD para compilação do APK Android via `gost-ci-android`, publicação no Cloudflare R2 e disparo de atualização na Pratilera.
- 100% de conformidade com GOST v2.0 (Lilya profile) e Gosplan hooks.

## 3. Critérios de Aceitação
- `cargo fmt -- --check`: Formatação aprovada.
- `cargo clippy --all-targets -- -D warnings`: Zero advertências.
- `cargo test --all-targets`: Todos os testes de unidade, componentes e empacotamento aprovados (14 testes).
- `cccp check --strict`: Auditoria de conformidade GOST 100%.

## 4. Laudo Técnico de Conclusão (Fase 8)
- Todos os 16 testes de componentes, mutação e empacotamento aprovados.
- Clippy e fmt estritamente limpos sem alertas.
- Auditoria CCCP estrita com 100% de conformidade GOST v2.0.
