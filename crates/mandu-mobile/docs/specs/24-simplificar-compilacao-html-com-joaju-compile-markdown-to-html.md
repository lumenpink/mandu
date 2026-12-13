# Especificação 24: Simplificar Compilação HTML com Joaju

- **ID do Ticket:** #24
- **Status:** Em Andamento (DD-TDD Fase 3)
- **Autora:** Lumen
- **Alinhamento:** GOST 3.0.0 (Rust)

## 1. Contexto & Motivação
No ticket #23, a renderização de prévia do `mandu-mobile` conectou o motor `joaju` encadeando duas chamadas separadas:
1. `mandu_core::preview::prepare_markdown_pipeline` (que executa pré-processamento de tags Obsidian, comentários `%%...%%`, wikilinks e citações).
2. `joaju::compile_markdown_to_html` (que recebia o resultado pré-processado e rodava internamente um segundo `preprocess_markdown` desnecessário).

Com a consolidação da esteira canônica no próprio `joaju` (Ticket #89 no joaju e Ticket #47 no mandu), o `joaju` agora é o SSOT canônico com suporte nativo a `ReferenceSource` (`Memory`, `FileSystem`, `Hybrid`) e fornece `joaju::compile_markdown_to_html_with_source(markdown, source)`.

Este ticket simplifica o componente de prévia móvel (`src/components/preview.rs`):
- Elimina o pré-processamento redundante de duas etapas.
- Alinha o `mandu-mobile` com o pipeline canônico unificado do ecossistema.

## 2. Árvore de Decisão Técnica (Para Natasha)
- **Opção A (Descartada):** Continuar chamando `prepare_markdown_pipeline` e repassar para `joaju::compile_markdown_to_html`.
  *Por que descartada:* Dupla passagem ineficiente no parser e quebra de responsabilidade arquitetural (o joaju é quem conhece as extensões de compilação Markdown -> HTML).
- **Opção B (Escolhida):** Usar `mandu_core::preview::prepare_markdown_pipeline` ou converter referências e invocar `joaju::compile_markdown_to_html_with_source` diretamente, ou utilizar a função de alta ordem de compilação fornecida pela esteira unificada. No `mandu-mobile`, `markdown_to_html_with_refs` recebe `Option<&HashMap<String, ReferenceMd>>`. Ao mapear para `joaju::compiler::references::ReferenceSource::Memory` e chamar `joaju::compile_markdown_to_html_with_source(markdown, source)`, o fluxo é executado em um único passo limpo.

## 3. Requisitos Técnicos
1. Em `Cargo.toml`:
   - Configurar `joaju = { version = "=0.2.0-dev.138", registry = "gambi", default-features = false, path = "../joaju" }` para vinculação local de desenvolvimento sincronizada.
2. Em `src/components/preview.rs`:
   - Refatorar `markdown_to_html_with_refs(markdown: &str, references: Option<&HashMap<String, ReferenceMd>>) -> String`.
   - Mapear referências para `joaju::compiler::references::ReferenceNote` e instanciar `joaju::compiler::references::ReferenceSource::Memory`.
   - Invocar `joaju::compile_markdown_to_html_with_source(markdown, source)`.
   - Manter o fallback de exibição amigável de erro de compilação caso a engine de markdown encontre algum erro de sintaxe irrecuperável.
3. Testes:
   - Validar que comentários Obsidian, citações `@silva2024`, wikilinks e tags continuam renderizando perfeitamente no teste de integração móvel `tests/mobile_citation_and_pipeline_spec.rs`.
