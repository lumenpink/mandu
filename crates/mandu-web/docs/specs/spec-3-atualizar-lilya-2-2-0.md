# Spec #3 — Atualizar perfil Lilya para 2.2.0

- **Ticket:** `#3`
- **Escopo:** `.gost/GOST.md`, `.gost/rules.toml`, `.gost/metadata.json`, `.cccprc`, `README.md`, `.forgejo/workflows/ci.yml`, `Cargo.toml`

## Árvore de Decisões
- **Escolha adotada:** migração linear `2.0.0 -> 2.1.0 -> 2.2.0` via `cccp profile upgrade`, alinhamento de `.gost/metadata.json`, `.cccprc`, `cargo fmt --check` no CI e substituição de dependências `path` locais pelas versões publicadas no registry `gambi` (`KOLLONTAI-016`).
- **Alternativa descartada:** manter dependências de caminho local no `Cargo.toml`.
