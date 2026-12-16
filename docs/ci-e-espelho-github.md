# CI e espelho no GitHub

Contrato permanente de como a CI do mandu se divide entre as duas forjas.
Parte da migração de CI externa (onda 2, ticket #103), no desenho fechado
da fábrica: checks fora de casa, publicação em casa.

## Canônica

A forja canônica é a Gambi (`gambi.2lp.in/lumen/mandu`): tickets, PRs,
ciclo cccp e releases nascem e fecham lá. O GitHub
(`github.com/lumenpink/mandu`) é espelho público (vitrine) e runner
externo de checks, alimentado por push mirror da Gambi.

Issues e PRs vivem na Gambi; merge é ato exclusivo da forja.

## Workflows

- `.forgejo/workflows/` — workflows canônicos da Gambi, cinco arquivos:
  - `ci.yml` — job `test` com os checks do workspace (fmt, clippy com
    `-D warnings`, `cargo test --all-targets`, testes do `mandu-core`
    com a feature `storage-mocambo` e auditoria cccp) e os jobs de CD
    `deploy-site` (Cloudflare Workers) e `deploy-banca` (build e
    publicação de pacotes pra Banca/R2), que são CD interno e continuam
    exclusivos deste arquivo.
  - `crate-mandu-gui.yml`, `crate-mandu-mobile.yml`,
    `crate-mandu-server.yml` e `crate-mandu-web.yml` — jobs `check` por
    caminho (mandu#76): `cargo check -p <crate> --all-targets` e
    `cargo test -p <crate>` quando o caminho do crate, do `mandu-core`
    ou dos manifestos do workspace muda.
- `.github/workflows/ci.yml` — espelho de checks pro GitHub Actions.
  Contém **somente** os jobs de verificação dos workflows canônicos (o
  job principal e os quatro jobs por crate), com os mesmos comandos e a
  mesma ordem, rodando no contêiner
  `ghcr.io/lumenpink/gost-ci-cross:latest` (a mesma imagem hermética,
  publicada no GHCR pela família gost-ci), sem segredos e sem nenhum
  passo de publicação ou deploy. Todos os jobs têm a guarda
  `if: github.server_url == 'https://github.com'`: se a Forgejo ler este
  arquivo pelo fallback, os jobs são pulados sem custo. Logo após o
  checkout, o passo
  `git config --global --add safe.directory "$GITHUB_WORKSPACE"`
  registra o workspace pro git do contêiner (sem isso ele recusa o
  diretório por *dubious ownership*).

  Desvio de forma, não de conteúdo: o GitHub não tem filtro de caminhos
  por job num arquivo só, então os quatro jobs por crate rodam em todo
  push/PR do espelho, em vez de só quando o caminho muda. É um
  superconjunto dos checks canônicos — nenhum check deixa de rodar.

A imagem de todos os workflows canônicos também passa a ser lida do
GHCR (`ghcr.io/lumenpink/gost-ci-cross:latest`, mesma tag `latest`): o
host muda, a imagem é a mesma, e o publish/CD continua em casa.

O Actions do espelho precisa estar habilitado no GitHub (repo criado
por push mirror nasce com Actions desabilitado; habilitado via API em
2026-12-16).

## Dependências internas

As dependências do registro da Gambi resolvem pela leitura pública e
anônima do registro, então o runner do GitHub resolve tudo sem nenhum
token: nenhum segredo mora no workflow do espelho. Os tokens que os
jobs canônicos injetam como env de job não são replicados no espelho.

## Regra de sincronia

Quem muda os passos de verificação muda os dois lados no mesmo ciclo,
mantendo comandos e ordem idênticos. Os jobs `deploy-site` e
`deploy-banca` existem só no workflow canônico. A equivalência é
travada pelo teste de contrato
`crates/mandu-core/tests/github_workflow_test.rs` (o workspace é
virtual, sem pacote na raiz, então o teste mora num crate membro).
