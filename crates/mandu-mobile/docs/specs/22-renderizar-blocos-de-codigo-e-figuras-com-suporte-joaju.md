# Especificação 22: Renderizar Blocos de Código e Figuras com Suporte Joaju

- **ID do Ticket:** #22
- **Status:** Concluído (DD-TDD Fase 9)
- **Autora:** Lumen
- **Alinhamento:** GOST 3.0.0 (Rust)

## 1. Contexto & Motivação
No `mandu-mobile`, o componente de pré-visualização (`src/components/preview.rs`) utilizava `pulldown-cmark` diretamente de forma simplificada, sem suporte aos motores especializados do ecossistema `joaju`:
1. Blocos de lírica (````lirica`) não exibiam análise métrica e escansão poética.
2. Blocos de diagramas (````wireframe`, ````sequence`, ````graph`) não eram compilados para SVG responsivo.
3. Blocos de código genéricos e cartões científicos (````rust`, ````typst`, ````joaju-table`, etc.) eram despejados como elementos `<pre><code>` brutos sem envelopes semânticos e identificação de linguagem (`data-language`).
4. Imagens com legenda não eram estruturadas como `<figure><img ...><figcaption>...`.

Conforme definido na arquitetura do ecossistema, o `joaju` é a Fonte Única da Verdade (SSOT) para compilação e renderização de Markdown tanto em PDF quanto em HTML, garantindo paridade total entre Desktop, Web e Mobile.

## 2. Requisitos Técnicos

### 2.1 Integração de Dependência Joaju
- Adicionar o crate `joaju` às dependências de `Cargo.toml` (`default-features = false`).
- Remover a dependência direta de compilação em `pulldown-cmark` no módulo de prévia, delegando integralmente para `joaju::compile_markdown_to_html`.

### 2.2 Motor de Pré-visualização (`src/components/preview.rs`)
- A função `markdown_to_html(markdown: &str) -> String` deve invocar `joaju::compile_markdown_to_html(markdown)`.
- Garantir que a saída HTML contenha:
  - Motores líricos estruturados com métrica e acentuação poética.
  - Motores de diagramas gerando SVGs nativos para visualização direta no WebView Dioxus.
  - Cartões de código estruturados em `<div class="joaju-code-block" data-language="...">`.
  - Imagens com texto alternativo ou título renderizadas em envelopes semânticos `<figure>`.

## 3. Critérios de Aceitação
1. Testes unitários cobrindo:
   - Renderização de blocos `lirica` com cartões de escansão.
   - Renderização de diagramas `wireframe`, `sequence` e `graph` como SVG embutido.
   - Envelopamento de código com atributo `data-language`.
   - Renderização semântica de `<figure>` e `<figcaption>`.
2. `cargo test`, `cargo fmt --check` e `cargo clippy --all-targets -- -D warnings` sem advertências.

## 4. Laudo de Fechamento (Fase 9)
- Joaju integrado como motor oficial de compilação Markdown para HTML (`joaju::compile_markdown_to_html`).
- Suporte nativo a cartões poéticos de Lírica com análise métrica.
- Renderização de diagramas SVG (`wireframe`, `sequence`, `graph`).
- Envelopamento semântico de blocos de código com linguagem e figuras com `<figure><figcaption>`.
- 65 testes automatizados aprovados no Quality Gate nativo.
