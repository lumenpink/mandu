# Spec #59 — Regra escrita: Joaju por crate para estado vivo, FFI para renderização estática

- **Ticket:** `#59` (regra escrita crate × FFI, sem código).
- **Origem:** SPEC-002 do ecossistema de arquivos Tulipa
  (`SPEC/SPEC-002-engine-planilhas-joaju.md`, seção 1: "Mandu depende
  da crate direto... Nada de FFI aqui: grade precisa de estado vivo
  (`UserModel`), não de renderização de mão única"), DISC-003.
- **Status:** regra vigente a partir de 2026-12-12. Este documento é o
  registro; nenhuma refatoração acompanha.
- **Escopo:** só esta spec. Código que um dia contradiga a regra se
  registra aqui e vira ticket próprio; não se refatora de carona.

## Problema

Duas vias de integração com o Joaju convivem no Mandu sem regra
escrita, e cada engine nova reabria a discussão:

1. **Crate direta** do registro local da Gambi: `joaju`
   (`=0.2.0-dev.254`, `default-features = false`) e `joaju-refs`
   (`=0.1.0-dev.12`) em `crates/mandu-core/Cargo.toml`.
2. **FFI da staticlib** pré-compilada (`libjoaju`, C-ABI) com wrapper
   seguro em `crates/mandu-core/src/joaju_ffi.rs`, desativada no
   Android com stubs que retornam erro (spec 50).

## A regra

O critério é a natureza da integração, não a engine:

- **Estado vivo vai por crate direta.** Qualquer integração que
  segure estado entre chamadas — grade de planilhas sobre o
  `UserModel` do IronCalc (SPEC-002), edição interativa, undo/redo,
  seleção, recálculo incremental — depende da crate da engine no
  registro `gambi`, Rust com Rust, versão exata. FFI de mão única não
  expressa esse estado sem inventar um protocolo de handles por cima
  da C-ABI, e é aí que nasce a dívida.
- **Renderização estática pode ir por FFI.** Transformação de mão
  única, entrada → saída, sem estado entre chamadas — bloco vira
  SVG/Typst, Markdown vira PDF — pode usar a staticlib via
  `joaju_ffi.rs`. É o uso atual: `render_chem`, `render_pedigree`,
  `render_lirica`, `render_wireframe`, `render_sequence`,
  `render_graph`, `compile_markdown_to_pdf`,
  `compile_typst_to_pdf`. O ganho é não compilar Typst e as engines
  pesadas dentro do Mandu (spec 25).
- **"Pode" não é "deve".** Renderização estática por crate direta
  também está dentro da regra quando a crate já está no grafo ou é
  leve. É o caso atual de `joaju::prepare_markdown` e dos tipos de
  `joaju-refs` no preview: transformação estática, via crate, sem
  contradição.
- **Engine nova decide pela pergunta única:** "segura estado entre
  chamadas?" Sim → crate. Não → FFI ou crate, pelo peso de compilar
  dentro do Mandu. A decisão se registra na spec da engine citando
  esta regra, sem reabrir a discussão geral.
- **Android segue o que a via impõe:** FFI continua desativada com
  stubs (spec 50); estado vivo por crate não tem esse buraco, mas
  peso de APK se mede antes de prometer (SPEC-002, riscos).

## Estado do código em 2026-12-12 (verificado, sem refatorar)

- Nenhum estado vivo passa por FFI hoje: tudo que `joaju_ffi.rs`
  expõe é renderização/compilação de mão única. Conforme.
- `prepare_markdown` e `joaju-refs` por crate: estático via crate,
  permitido pela regra. Conforme.
- A grade de planilhas (SPEC-002, crate `joaju-planilhas` futura)
  nasce por crate direta no Mandu; o Joaju re-exporta só a
  renderização estática da planilha embutida. É a aplicação que
  motivou a regra.

## Critérios de aceite

- Regra registrada neste arquivo, referenciando a SPEC-002 do
  ecossistema. Feito neste PR, só documentação.
- Nenhuma mudança de código, nenhuma refatoração de carona.
