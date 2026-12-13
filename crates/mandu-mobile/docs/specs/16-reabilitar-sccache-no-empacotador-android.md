# Especificação Técnica — Ticket #16

## perf(build): reabilitar sccache no empacotador android

### 1. Objetivo
Reabilitar o uso dinâmico de `sccache` como `RUSTC_WRAPPER` no empacotador Android (`scripts/package-apk.sh`) e no pipeline de CI (`.forgejo/workflows/ci.yml`), acelerando a compilação de ~15 minutos para menos de 1 minuto em builds subsequentes e prevenindo timeouts no runner do Forgejo.

### 2. Causa Raiz
No ticket #3, `export RUSTC_WRAPPER=""` foi adicionado preventivamente devido a instabilidades históricas do sccache durante cross-compilação com NDK antigo. Com o toolchain atualizado e estável, desativar o wrapper forçava a recompilação completa de 457 crates a cada bump de versão do CCCP, culminando em `context deadline exceeded` no Forgejo runner.

### 3. Mudanças Previstas
1. **`scripts/package-apk.sh`**:
   - Detectar presença do binário `sccache` via `command -v sccache`.
   - Se presente, definir `export RUSTC_WRAPPER="$(command -v sccache)"`.
   - Manter `export CARGO_INCREMENTAL="0"` (recomendação oficial do sccache para cache limpo).
2. **`.forgejo/workflows/ci.yml`**:
   - Remover `RUSTC_WRAPPER: ""` da seção `env`.
3. **Testes Unitários**:
   - Adicionar teste em `tests/mobile_packaging_and_metadata_test.rs` verificando a detecção e ativação condicional do `sccache`.

### 4. Decisões de Arquitetura e Rastreabilidade (Natasha)
- *Decisão*: Ativação condicional baseada na disponibilidade no `PATH` (`command -v sccache`).
- *Motivo*: Se um ambiente ou desenvolvedora não possuir `sccache` instalado localmente, o script continua funcionando normalmente sem erros ou quebras, enquanto runners e ambientes com `sccache` aproveitam o cache imediatamente.
