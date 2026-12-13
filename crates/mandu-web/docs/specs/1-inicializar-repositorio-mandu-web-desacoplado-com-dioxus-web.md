# Especificação Técnica: Inicialização do Repositório mandu-web

**Ticket**: #1  
**Fase GOST**: DD-TDD Fase 3 (Spec)  
**Status**: Aprovado  
**Data**: 2026-11-07  
**Autor**: Lúmen  

---

## 1. Contexto e Motivação

O projeto `mandu` foi desacoplado em repositórios especializados para permitir compilações modulares, reduzir complexidade de dependências e acelerar ciclos de desenvolvimento.

O cliente web `mandu-web` é o aplicativo WebAssembly compilado com o framework Dioxus 0.7 (`dioxus-web`), compartilhando componentes de interface e lógicas declarativas com o `mandu-mobile` sem arrastar o runtime SQLite / C-bindings (`mandu-core`), que são incompatíveis com o target puro `wasm32-unknown-unknown`.

---

## 2. Decisões Arquiteturais

1. **Standalone Repository**: O repositório `mandu-web` é independente, versionado via SemVer 2.0.0 com conformidade estrita às normas GOST v2.0.0.
2. **Desacoplamento do mandu-core**: Não depende de `libsqlite3-sys` ou bindings C nativos, garantindo compilação WASM nativa sem necessidade de emulação em clang/musl.
3. **Consumo de mandu-mobile**: Consome os componentes Dioxus e contratos de cofre de `mandu-mobile` (versão canônica do registro Gambi ou path local no workspace).
4. **Deploy Cloudflare Workers**: O repositório inclui assets estáticos em `site/` prontos para deploy via Cloudflare Workers / Pages no pipeline de CI.

---

## 3. Critérios de Aceite e Validação

- [x] Arquitetura desacoplada sem dependências mortas ou incompatíveis com WASM.
- [x] Suporte ao target `wasm32-unknown-unknown` verificado com sucesso (`cargo check --target wasm32-unknown-unknown`).
- [x] Testes unitários nativos validados (`cargo test --all-targets`).
- [x] Formatação (`cargo fmt --check`) e lints (`cargo clippy --all-targets -- -D warnings`) sem erros nem avisos.
- [x] Auditoria estrita CCCP 100% conforme (`cccp check --strict`).

---

## 4. Relatório Técnico do Quality Gate (Fase 8)

- **Formatação (`cargo fmt --check`)**: Concluída com sucesso (zero desvios).
- **Linter Estrito (`cargo clippy --all-targets -- -D warnings`)**: Concluído com sucesso (zero avisos).
- **Testes Unitários e Mutação (`cargo test --all-targets`)**: 3 testes aprovados (`test_package_identity`, `test_package_mutation_resistance`, `test_package_version_and_metadata`).
- **Target WASM (`cargo check --target wasm32-unknown-unknown`)**: 100% aprovado sem erros de compilação ou de toolchain C.
- **Auditoria de Conformidade (`cccp check --strict`)**: 100% de conformidade (13/13 verificações aprovadas).
