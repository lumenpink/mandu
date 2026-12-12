# Spec #60 — Paridade Android: preview Joaju completo via crate direta

- **Ticket:** `#60` (paridade Android: preview Joaju completo, FFI
  desligado hoje).
- **Regra aplicável:** spec #59 — estado vivo por crate direta;
  renderização estática pode ir por FFI **ou** por crate quando a
  crate já está no grafo ou é leve ("pode" não é "deve").
- **Status:** implementada nesta branch; PDF no Android segue dívida
  conhecida (ver "Fora de escopo").

## Causa do desligamento (spec 50, verificada no código)

O FFI não está desligado por tamanho nem por feature: está desligado
por **link**. A staticlib `libjoaju.a` publicada é compilada contra
glibc (`libjoaju-aarch64-linux.a`); o `build.rs` casava qualquer alvo
`aarch64` com esse artefato e o link no Android quebrava com símbolos
duplicados do runtime Rust (`__rustc::__rust_foreign_exception`,
`rust_eh_personality`, `joaju_compile_markdown_to_html`) e símbolos
glibc ausentes na Bionic (`posix_spawn_file_actions_addchdir_np`,
`__xpg_strerror_r`). A spec 50 escolheu desligar: `build.rs` retorna
cedo para alvo `android` e `joaju_ffi.rs` expõe stubs que retornam
`Err` para as 8 funções. Efeito colateral: o preview de blocos
`chem`/`pedigree` no Android cai no SVG de fallback
(`preview.rs::render_block_svg`) e lírica/wireframe/sequence/graph
retornam erro.

## Descoberta que muda o custo (verificada em 2026-12-12)

A crate `joaju` (`=0.2.0-dev.254`, `default-features = false`) **já é
dependência direta** do `mandu-core` (uso atual:
`joaju::prepare_markdown`) e re-exporta as seis renderizações
estáticas com assinaturas idênticas às do wrapper FFI:

| Função do wrapper | Crate direta |
|---|---|
| `render_chem(&str, Option<&str>) -> Result<(String, String), String>` | `joaju::render_chem` |
| `render_pedigree(&str, Option<&str>) -> Result<(String, String), String>` | `joaju::render_pedigree` |
| `render_lirica(&str) -> Result<String, String>` | `joaju::render_lirica` |
| `render_wireframe(&str) -> Result<String, String>` | `joaju::render_wireframe` |
| `render_sequence(&str) -> Result<String, String>` | `joaju::render_sequence` |
| `render_graph(&str) -> Result<String, String>` | `joaju::render_graph` |

São engines Rust puras (subcrates `joaju-chem`, `joaju-pedigree`,
`joaju-lirica`, `joaju-wireframe`, `joaju-sequence`, `joaju-graph`),
já compiladas no grafo atual — hoje o mesmo código existe **duas
vezes** no desktop: na crate (dev.254) e dentro da staticlib
(dev.137), com duplicidade de símbolos tolerada via
`--allow-multiple-definition`. O ganho que justificava o FFI na
spec 25 é não compilar o **Typst** em árvore; essas seis engines não
são Typst.

Já o PDF é diferente: dentro da própria crate `joaju`,
`compile_typst_to_pdf` com a feature `pdf` é FFI para símbolos
`joaju_pdf_*` de outra staticlib e retorna `Err` em
`target_os = "android"`. Não existe caminho "crate direta" para o
PDF hoje; ele é o motor pesado que a spec 50 decidiu não empacotar
no APK.

## Decisão (árvore para Natasha)

- **Alternativa A (descartada): ligar o FFI no Android** compilando
  `libjoaju.a` contra a Bionic por ABI e publicando o artefato.
  Custo: pipeline novo no repo `joaju`, artefato com Typst dentro do
  APK, e a decisão da spec 50 (cliente móvel leve) seria revertida
  sem medição que a justifique. Risco de link/runtime alto.
- **Alternativa B (descartada): delegar para a crate só no Android**
  (`#[cfg(target_os = "android")]`), mantendo FFI no desktop. O
  caminho Android nunca compilaria nos testes de host/CI deste repo
  (sem target Android no CI), ou seja, paridade sem verificação —
  exatamente o tipo de dívida que o ticket quer encerrar. E manteria
  a duplicação crate × staticlib no desktop.
- **Alternativa C (escolhida): as seis renderizações estáticas vão
  por crate direta em todas as plataformas** (permitido pela regra
  do #59: crate já no grafo); o FFI `joaju_ffi.rs` fica só com o que
  é FFI de verdade — `compile_markdown_to_pdf` e
  `compile_typst_to_pdf` — e o stub Android passa a cobrir só o PDF.
  O preview Android fica completo porque roda o **mesmo código**
  testado no host; não há caminho exclusivo de Android para quebrar
  sem ninguém ver.

## Peso / tamanho

- Dependência nova: **nenhuma**. `Cargo.toml`/`Cargo.lock` intactos.
- As subcrates das seis engines já são compiladas hoje como
  dependências da crate `joaju`; a mudança só passa a referenciar os
  símbolos (antes passíveis de dead-strip no link final). O delta de
  tamanho do binário de host é medido no laudo do PR como proxy; o
  delta de APK só é mensurável no repo `mandu-mobile` (ver abaixo),
  com a expectativa de ser pequeno frente ao Typst que **não** entra.
- No desktop, sai a referência aos símbolos de render da staticlib;
  a staticlib continua linkada por causa do PDF.

## Fora de escopo / dívida que permanece

1. **PDF no Android continua stub** (erro explícito), pela decisão da
   spec 50. Fechar isso exige compilar o motor Typst/`joaju-pdf`
   para a Bionic, publicar artefato por ABI, medir o APK e reverter
   conscientemente a decisão de cliente leve. É ticket próprio, não
   carona neste.
2. **O APK não nasce neste repo.** Desde a spec 39 o `mandu-mobile`
   é repo próprio (`lumen/mandu-mobile`) e consome `mandu-core` do
   registro local (`=0.1.0-dev.429`, `default-features = false` na
   última leitura). A paridade chega ao APK quando uma versão nova
   do `mandu-core` for publicada no registro e o `mandu-mobile`
   atualizar o pin — passo seguinte, fora deste PR. O
   `scripts/package-apk.sh` deste repo aponta para
   `crates/mandu-mobile`, que não existe mais aqui (órfão da spec
   39); registrado, não corrigido de carona.
3. **Verificação Android neste ambiente:** sem NDK, sem SDK, sem
   target `aarch64-linux-android` instalado e sem `dx` — não há como
   compilar o APK aqui. A mitigação é estrutural (alternativa C): o
   código do preview é o mesmo em todas as plataformas e é testado
   no host; resta no `joaju_ffi.rs` um teste `#[cfg(target_os =
   "android")]` atualizado (renders OK, PDF `Err`) para rodar onde
   houver target Android.

## Critérios de aceite

- `render_chem`, `render_pedigree`, `render_lirica`,
  `render_wireframe`, `render_sequence` e `render_graph` delegam
  para a crate `joaju`, sem `extern "C"` para elas e sem stub
  Android.
- `compile_markdown_to_pdf`/`compile_typst_to_pdf` seguem FFI fora
  do Android e stub com erro explícito no Android; `build.rs`
  continua sem linkar a staticlib em alvo Android.
- Testes: renders funcionais (host), contrato de fonte (delegação
  para a crate, `extern` só com símbolos de PDF), mutação do
  contrato, e o teste Android atualizado.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` e
  `cargo test` verdes; CI verde antes do merge.
