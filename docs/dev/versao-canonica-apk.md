# Versão canônica do APK Android (gost#87, mandu#105)

Este documento é a especificação permanente de como o APK `in.twolp.mandu`
recebe versão, como a conformidade é conferida e como ele é republicado na
Pratilera. Ele implementa neste repo a regra-mãe de `lumen/gost#87`
(versão canônica), a mesma já aplicada em quati#31 e tatupeba#36.

## Regra

1. **Fonte única.** A versão do APK é o conteúdo integral do arquivo
   `VERSION` na raiz do repo, no commit de onde o APK foi construído — a
   versão que o cccp calcula. Não existe segunda versão: nem a do índice
   da Pratilera, nem a embutida no app divergem dela.
2. **versionName = `VERSION` exato.** Sem recorte de sufixo, sem compor
   com data ou sha por fora: o `+data.sha` que aparece no versionName já
   faz parte do próprio `VERSION` dev calculado pelo cccp.
3. **versionCode = contador dev.** O `versionCode` é o inteiro `N` do
   trecho `-dev.<N>` do `VERSION` (ex.: `0.1.0-dev.437+20261212.194eb07`
   → versionCode `437`). Dentro do regime dev o contador é monotônico e
   nunca reutilizado, porque o cccp só o incrementa.
4. **Fail-fast na borda (GOST §2.3).** Se o `VERSION` não trouxer
   `-dev.<N>` (ex.: versão estável `0.1.0`), o empacotamento aborta com
   `ERR_VERSION_CODE_UNDEFINED`: não há fallback por data, por hash nem
   composto. O mapeamento de versionCode para releases estáveis será
   definido em ticket próprio antes de qualquer publicação estável.
5. **Check do artefato.** Depois de montado e assinado, e antes de
   qualquer sincronização com a Pratilera, o APK gerado é conferido
   contra o `VERSION` do commit. Divergência é erro fatal
   (`ERR_VERSION_DIVERGENCE`) e nada é publicado.

## Onde cada peça vive

- **Empacotador canônico:** `crates/mandu-mobile/scripts/package-apk.sh`
  (desde o monorepo, mandu#72). É ele que carimba `versionName` e
  `versionCode` nos `build.gradle.kts` gerados pelo Dioxus.
  A cópia legada em `scripts/package-apk.sh` na raiz é anterior ao
  monorepo, não carimba o Gradle e está fora do caminho canônico;
  removê-la (com os testes que a referenciam) é débito registrado para
  ticket próprio, não parte deste ciclo.
- **Derivação e check:** `crates/mandu-mobile/scripts/check-apk-version.sh`
  concentra as duas operações, para o empacotador e a CI usarem a mesma
  fonte:
  - `check-apk-version.sh --version-code` imprime o versionCode derivado
    do `VERSION` (ou aborta com `ERR_VERSION_CODE_UNDEFINED`);
  - `check-apk-version.sh <apk>` lê o `aapt dump badging` do APK e exige
    pacote `in.twolp.mandu`, versionName idêntico ao `VERSION` e
    versionCode idêntico ao derivado; divergência aborta com
    `ERR_VERSION_DIVERGENCE`. Sem `aapt` disponível, aborta com
    `ERR_AAPT_AUSENTE` — na CI hermética a ferramenta pertence à imagem
    do runner (gost-ci), nunca a um passo de instalação no workflow.
- **CI:** o workflow `.forgejo/workflows/crate-mandu-mobile.yml` roda a
  suíte `crates/mandu-mobile/tests/test-check-apk-version.sh`, que
  exercita a derivação e o check com um `aapt` dublê determinístico e
  fixtures de badging: fixture conforme passa; fixture com versionName
  ou versionCode divergente falha com `ERR_VERSION_DIVERGENCE`. É essa
  suíte que prova o vermelho sem precisar da toolchain Android na CI.
  O empacotador também invoca o check sobre o APK real antes do sync.

## Republicação na Pratilera

A republicação roda onde a toolchain Android e a keystore oficial
`in_twolp` existem (máquina de build da Lumen), nunca na CI atual, que
não constrói o APK:

```sh
cd crates/mandu-mobile
bash scripts/package-apk.sh --apk --sync-pratilera
```

O script carimba a versão canônica, confere o APK (passo 5) e só então
copia o APK e os metadados fastlane para a Banca, cujo gerador
(`scripts/gerar-pratilera.py`) regenera `index-v1.json`. A prova do
aceite é na ponta: o índice publicado exibindo versionName idêntico ao
`VERSION` do commit e versionCode igual ao contador dev.

## Decisões recusadas

- **versionCode por data (`date +%y%m%d%H`)** — era o comportamento até
  o dev.140 publicado (versionCode `26111607`): não deriva da versão
  canônica, não é monotônico em relação ao contador e mascara a
  estagnação do versionName. Abolido.
- **versionCode composto (contador + data)** — duas fontes para um
  número só; quebra a leitura direta "versionCode é o contador dev" que
  os demais apps da Pratilera (Lauda, La Craia, Mocambo) já seguem.
- **Fallback silencioso para versão estável** — proibido pelo fail-fast
  da GOST §2.3; ver ponto 4.
- **Conferir só o nome do arquivo do APK** — o check lê o badging real
  do artefato; nome de arquivo não é identidade.

## Nota de monotonicidade (legado)

O versionCode legado `26111607` (data) é numericamente maior que
qualquer contador dev atual. Ao republicar com o contador canônico, o
índice passa a exibir o regime novo, monotônico dali em diante; aparelhos
com o APK legado instalado não recebem a troca como "atualização"
automática pelo Android (seria um downgrade numérico) e precisam
reinstalar. É consequência conhecida e aceita da regra-mãe: a anomalia
era o código por data, não o contador.
