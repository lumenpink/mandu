# Spec #62 — CI sem token nos jobs que só baixam crates

- **Ticket:** `#84` (ci: tirar token do credentials.toml nos jobs que só baixam crates).
- **Origem:** auditoria de tokens de 2026-12-13. Autorização expressa da Lumen
  em 2026-12-13 para resolver os tickets pendentes dos repos, com merge
  autorizado nesta frente.

## Problema

Os workflows escreviam o token do registro da Gambi em
`$HOME/.cargo/credentials.toml` só para baixar crates. O registro declara
`auth-required: false` e responde sem autenticação — verificado ao vivo em
2026-12-13: `GET /api/packages/lumen/cargo/config.json` responde 200 sem
credencial. Token só é necessário para publicar pacote (`cargo publish`) e
para push; nenhum workflow deste repo executa `cargo publish`.

## Escopo fechado — o que entra

1. Remover o bloco que escreve `credentials.toml` (extração do token,
   `RAW_TOKEN` e o `printf`) de:
   - job `test` de `.forgejo/workflows/ci.yml`;
   - `.forgejo/workflows/crate-mandu-gui.yml`;
   - `.forgejo/workflows/crate-mandu-mobile.yml`;
   - `.forgejo/workflows/crate-mandu-server.yml`;
   - `.forgejo/workflows/crate-mandu-web.yml`.
2. Manter a configuração do registro (URL `sparse+https://gambi.2lp.in/api/packages/lumen/cargo/`)
   em `$HOME/.cargo/config.toml`, sem token.
3. **Não tocar** no job `deploy-banca` de `ci.yml`: ele faz push para o repo
   da Banca e mantém o bloco como está, conforme o aceite do ticket
   ("não tocar em job que publica pacote ou faz push").

## Fora de escopo

- Variáveis de ambiente com token nos jobs (usadas por outros passos, ex.
  download de artefatos); o ticket trata só do `credentials.toml`.
- Publicação de crates: não existe neste repo.

## Aceite

- Nenhum job de teste/build escreve `credentials.toml` com token
  (`grep -rn credentials.toml .forgejo/workflows/` só encontra o
  `deploy-banca`).
- YAML dos cinco workflows válido.
- Suíte local não é afetada (mudança só de CI); o verde de ponta a ponta é
  do CI do PR.
