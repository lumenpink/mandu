# Spec #29 — Atualizar perfil Lilya para 2.2.0

- **Ticket:** `#29`
- **Escopo:** `.gost/GOST.md`, `.gost/rules.toml`, `.gost/metadata.json`, `.cccprc`, `README.md`, `.forgejo/workflows/ci.yml`

## Árvore de Decisões
- **Escolha adotada:** migração linear `2.0.0 -> 2.1.0 -> 2.2.0` via `cccp profile upgrade`, adicionando `.gost/metadata.json`, `primary_forge_domain = gambi.2lp.in` em `.cccprc`, rodapé Lilya em `README.md` e `cargo fmt --check` no CI.
- **Alternativa descartada:** manter perfil legado `profile.md` sem conformidade com `cccp check --strict`.
