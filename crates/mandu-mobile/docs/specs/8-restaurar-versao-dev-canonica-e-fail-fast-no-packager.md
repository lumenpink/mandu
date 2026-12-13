# Especificação Técnica — Ticket #8

## fix(android): restaurar versao dev canonica e fail-fast no packager

### 1. Objetivo
Restaurar a linhagem canônica de desenvolvimento do SemVer 2.0.0 gerenciada pelo CCCP (`0.1.0-dev.*`), eliminando metadados de release estável prematura (`0.1.1`), e implementar política estrita de leitura fail-fast no script de empacotamento `scripts/package-apk.sh` sem fallbacks ou defaults silenciosos.

### 2. Causa Raiz
1. O repositório foi indevidamente marcado com a release `0.1.1` e a tag Git `v0.1.1`. Por invariante do CCCP, ter zero commits após uma tag Git estagna o cálculo preditivo em modo release estável (`is_release: true`), mascarando o estado de desenvolvimento contínuo do projeto.
2. O arquivo `scripts/package-apk.sh` continha um fallback silencioso (`APP_VERSION="0.1.0-dev.1"`), mascarando eventuais problemas de leitura ou ausência do arquivo `VERSION` canônico gerenciado pelo CCCP.

### 3. Mudanças Previstas
1. **Restaurar Versão Canônica**:
   - `VERSION` deve conter a versão canônica calculada pelo CCCP para o estágio atual de desenvolvimento.
   - `Cargo.toml` deve sincronizar com o arquivo `VERSION`.
   - `CHANGELOG.md` deve mover as alterações da seção prematura `## [0.1.1]` de volta para `## [Unreleased]`.
2. **Leitura Fail-Fast no `scripts/package-apk.sh`**:
   - Eliminar fallbacks genéricos (`0.1.0-dev.1`).
   - Validar estritamente que o arquivo `VERSION` existe e não está vazio (`test -s "$VERSION_FILE"`).
   - Abortar a execução imediatamente com `exit 1` e mensagem descritiva caso o arquivo esteja ausente ou vazio.
3. **Testes Unitários e de Mutação**:
   - Assegurar em `tests/mobile_packaging_and_metadata_test.rs` que o script `package-apk.sh` valida a existência e não-vacuidade de `VERSION` de forma fail-fast e aborta com erro caso ausente.
   - Assegurar em `tests/mobile_mutation_edge_cases_test.rs` que mutantes tolerantes ou fallbacks permissivos são aniquilados.
