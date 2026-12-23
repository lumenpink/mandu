# Empacotamento Android do mandu-mobile

Regras vigentes do empacotador canônico
`crates/mandu-mobile/scripts/package-apk.sh`. Destilado na faxina do
mandu#112 das specs herdadas do antigo repo `mandu-mobile`
(tickets #3–#9, #15, #16 e #18), conferido contra o script atual.
A versão do APK (versionName/versionCode e o check do artefato) tem
documento próprio: `docs/dev/versao-canonica-apk.md`.

## Identidade do pacote

- O pacote é `in.twolp.mandu` em todas as camadas, sem exceção:
  - `Dioxus.toml` declara `identifier = "in.twolp.mandu"` em
    `[bundle]` e em `[android]`. A chave é `identifier`, não
    `package`: a CLI do Dioxus ignora `package` e cai no template
    padrão `com.example.ManduMobile`.
  - O empacotador injeta `applicationId` e `namespace` varrendo
    recursivamente **todos** os `build.gradle.kts` gerados (o arquivo
    efetivo fica em `app/build.gradle.kts`, não na raiz do projeto
    Gradle) e substitui `com.example.ManduMobile` nos
    `AndroidManifest.xml`.
- Antes de montar, o empacotador apaga APKs residuais do projeto
  Gradle e, ao final, seleciona o APK de **release** (nunca o
  `app-debug.apk` que a CLI gera antes da intervenção no Gradle),
  conferindo o pacote com `aapt dump badging`.

## Escape da palavra reservada `in` no Kotlin

`in` é palavra reservada do Kotlin, e o template da CLI gera
`typealias BuildConfig = in.twolp.mandu.BuildConfig` sem escape, o que
quebra o `kotlinc`. Duas defesas, ambas vigentes:

- `android/MainActivity.kt` é o arquivo canônico da Activity
  (declarado via `android_main_activity` no `Dioxus.toml`) e traz o
  typealias escapado: `` `in`.twolp.mandu.BuildConfig ``.
- O empacotador varre os `.kt` gerados e escapa ocorrências não
  escapadas de `in.twolp.mandu`.

## Assinatura: fail-fast, sem segredo no script

- A assinatura usa a chave oficial `in_twolp_release.keystore`. As
  credenciais são lidas de `in_twolp_release.properties` (junto à
  keystore, em `~/.android` ou `/root/.android`) ou das variáveis de
  ambiente `MANDU_KEYSTORE_PASS`, `MANDU_KEY_ALIAS` e
  `MANDU_KEY_PASS`, com precedência do ambiente. Nenhuma senha vive
  hardcoded no script.
- Erro do `apksigner` nunca é suprimido: `apksigner verify` falhou ou
  não validou, o empacotamento aborta com `exit 1`. Publicar APK sem
  assinatura íntegra é impossível por desenho — o Android rejeitaria
  a instalação (`INSTALL_PARSE_FAILED_NO_CERTIFICATES`).
- Sem credencial, sem assinatura (mandu#116): keystore presente e
  qualquer uma das três credenciais (senha da store, alias, senha da
  chave) ausente das duas fontes — propriedades e ambiente —, o
  empacotamento aborta com `ERR_KEYSTORE_CREDENCIAIS_AUSENTES`,
  nomeando o que falta, sem invocar o `apksigner`. Não existe
  senha-padrão embutida em nenhum dos dois empacotadores (o canônico
  e o `scripts/package-apk.sh` da raiz): o fallback que preenchia as
  credenciais com valor embutido foi removido, restaurando o desenho
  original da assinatura (spec #7 do antigo repo mandu-mobile).

## Ícone oficial, sem o robô do Android

- `Dioxus.toml` declara `icon = ["assets/icon.png"]` em `[bundle]` e
  `[android]`, e o empacotador valida o asset (existência e tamanho
  mínimo) em modo fail-fast.
- Declarar no manifesto não basta: o template da CLI cria
  `mipmap-anydpi-v26/` com adaptive-icon apontando para o vetor do
  robô padrão, e no Android 8.0+ esse diretório tem precedência sobre
  os PNGs de densidade. Por isso o empacotador, na injeção:
  remove `mipmap-anydpi-v26/`, apaga `ic_launcher*.webp` (que
  conflitariam com os PNGs no AAPT2) e os drawables legados do robô,
  e copia `assets/icon.png` como `ic_launcher.png` e
  `ic_launcher_round.png` em todas as densidades `mipmap-*dpi`.
  A limpeza de `.webp` roda também antes do `dx build`, para um
  `target/` reutilizado não quebrar a compilação.
- Na interface, o ícone é embutido como data URI base64
  (`MANDU_ICON_DATA_URI`) no cabeçalho: a WebView do Android não
  resolve caminho relativo de asset local de forma confiável.

## Alvos e cache de compilação

- Alvo padrão de release: `aarch64-linux-android` (os aparelhos
  reais). `x86_64-linux-android` (emuladores) só compila com
  `COMPILE_X86_64=true` ou `BUILD_ALL_ARCHS=true`. Compilar os dois
  sempre dobrava o custo da árvore do Dioxus no runner, sem benefício
  para a entrega.
- A compilação é sequencial de propósito, para não saturar CPU/RAM
  do runner.
- `sccache` é condicional: presente no `PATH`, vira `RUSTC_WRAPPER`;
  ausente, o script segue sem ele. O diretório de cache preferido é
  `/var/cache/sccache` (SSD), e `CARGO_INCREMENTAL=0` acompanha o
  uso do sccache.
- O empacotador injeta ainda `useLegacyPackaging = true` em
  `packaging.jniLibs` nos Gradle gerados, para o carregamento
  correto das bibliotecas nativas.
