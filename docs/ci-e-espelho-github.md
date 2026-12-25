# CI e espelho no GitHub

Contrato permanente de como a CI do mandu se divide entre as duas forjas.
Parte da migração de CI externa (onda 2, ticket #103), no desenho fechado
da fábrica: checks fora de casa, publicação em casa. A esteira de
publicação do APK foi revista em 2026-12-25 (ticket #124, decisão da
dona): o espelho do GitHub publica o pacote e notifica o Gossnab pelo
molde do Lauda — o Actions da Gambi está desligado e o CD dos workflows
canônicos não roda, então a cláusula "publicação em casa" deixou de
descrever a realidade e foi revogada neste repo.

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
- `.github/workflows/ci.yml` — espelho de checks pro GitHub Actions,
  com os jobs de verificação dos workflows canônicos (o job principal
  e os quatro jobs por crate), com os mesmos comandos e a mesma
  ordem, rodando no contêiner
  `ghcr.io/lumenpink/gost-ci-cross:latest` (a mesma imagem hermética,
  publicada no GHCR pela família gost-ci). Todos os jobs de check têm
  a guarda `if: github.server_url == 'https://github.com'`: se a
  Forgejo ler este arquivo pelo fallback, os jobs são pulados sem
  custo. Logo após o checkout, o passo
  `git config --global --add safe.directory "$GITHUB_WORKSPACE"`
  registra o workspace pro git do contêiner (sem isso ele recusa o
  diretório por *dubious ownership*).

  Desvio de forma, não de conteúdo: o GitHub não tem filtro de caminhos
  por job num arquivo só, então os quatro jobs por crate rodam em todo
  push/PR do espelho, em vez de só quando o caminho muda. É um
  superconjunto dos checks canônicos — nenhum check deixa de rodar.

  Desde o ticket #124, o mesmo arquivo carrega a **esteira de
  publicação do APK** (molde do Lauda), a jusante dos checks:
  - `build-apk` — roda o empacotador canônico do crate
    (`crates/mandu-mobile/scripts/package-apk.sh`, mandu#105) na
    imagem `gost-ci-android`, confere a versão canônica do APK
    (gost#87) e sobe o artefato `mandu-apk-<versão>`. O APK sai com
    assinatura descartável; quem assina de release é o Kombinat na
    delivery (kombinat#75).
  - `publish` (`needs: [build-apk]`) — sobe o `mandu.apk` pro pacote
    genérico `mandu` da forja via `cccp package upload`, na versão do
    `VERSION` do commit, e emite o descritor do artefato. As
    coordenadas da forja vêm das variáveis do repo
    (`FORGE_URL`/`FORGE_REPO`); sem elas, o passo pula como verde.
  - `notify` (`needs: [publish]`) — monta o `ci-manifest.json`,
    publica na release `latest` e chama o receptor `ci_ready` do
    Gossnab com o token OIDC efêmero do run (molde gossnab#119/#120;
    destino e audiência por `GOSSNAB_URL`/`GOSSNAB_AUDIENCE`).
  - `version-bump` (`needs: [publish]`) — devolve a próxima versão
    dev à main pelo PR curto (gost#85), mergeado pelo próprio job
    com o veredito verde do GitHub pro head exato. A ordem
    publish -> bump é a trava da versão fantasma (gossnab#135).

  O gatilho de `push` do espelho cobre qualquer branch (`'**'`): é o
  que dá run pro head da branch curta de bump, cujo veredito o
  próprio job de bump lê. A entrega declarada mora em
  `.gost/delivery.toml` (frente mobile, `in.twolp.mandu`).

A imagem de todos os workflows canônicos também passa a ser lida do
GHCR (`ghcr.io/lumenpink/gost-ci-cross:latest`, mesma tag `latest`): o
host muda, a imagem é a mesma. Os jobs de CD dos canônicos
(`deploy-site`/`deploy-banca`) seguem registrados nos arquivos da
forja, mas não executam — o Actions da Gambi está desligado na
instância inteira; a publicação viva é a do espelho, acima.

O Actions do espelho precisa estar habilitado no GitHub (repo criado
por push mirror nasce com Actions desabilitado; habilitado via API em
2026-12-16).

## Dependências internas

As dependências do registro da Gambi resolvem pela leitura pública e
anônima do registro, então os jobs de check resolvem tudo sem nenhum
token. Os jobs da esteira de publicação usam o secret
`GAMBI_2LP_IN_TOKEN` dos Actions secrets do espelho (publicação do
pacote e o PR de bump) — sem ele, publish e bump morrem ruidosos
(`ERR_BUMP_PUSH`), por desenho. Os tokens que os jobs canônicos
injetam como env de job não são replicados no espelho.

## Regra de sincronia

Quem muda os passos de verificação muda os dois lados no mesmo ciclo,
mantendo comandos e ordem idênticos. Os jobs `deploy-site` e
`deploy-banca` existem só no workflow canônico. A equivalência é
travada pelo teste de contrato
`crates/mandu-core/tests/github_workflow_test.rs` (o workspace é
virtual, sem pacote na raiz, então o teste mora num crate membro) —
que também trava a esteira de publicação do #124 e a declaração de
entrega em `.gost/delivery.toml`.
