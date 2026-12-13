# Especificação 23: Integrar Mandu-Core Local e Citation Picker no Mobile

- **ID do Ticket:** #23
- **Status:** Em Andamento (DD-TDD Fase 3)
- **Autora:** Lumen
- **Alinhamento:** GOST 3.0.0 (Rust)

## 1. Contexto & Motivação
A visão arquitetural do Mandu estabelece que o `mandu-core` seja a Fonte Única da Verdade (SSOT) compartilhada entre todas as frentes (`mandu-tui`, `mandu-gui`, `mandu-server`, `mandu-mobile` e `mandu-web`), cabendo às interfaces apenas prover os componentes e eventos visuais.
No `mandu-mobile`, a gestão de notas e prévia havia se distanciado do núcleo compartilhado.
Este ticket restaura o vínculo com o `mandu-core`:
1. Integração de `mandu-core` com a feature `storage-local` para indexação em SQLite in-memory / local e extração de referências.
2. Inclusão de um seletor visual de citações bibliográficas (`CitationModal` / `CitationPicker`), acionável pela barra de ferramentas móvel (`[@]` ou botão de citação).
3. Filtro padrão pelas coleções da nota ativa (`ref_collections` no frontmatter) com alternância fluida para visualização irrestrita de todas as referências.
4. Conexão da esteira de pré-processamento Joaju (`prepare_markdown_pipeline`) antes da compilação em HTML via `joaju::compile_markdown_to_html`, garantindo expurgo de comentários `%%...%%`, formatação de callouts, wikilinks e citações no mobile.

## 2. Requisitos Técnicos

### 2.1 Dependência `mandu-core`
- Adicionar `mandu-core = { path = "../mandu/crates/mandu-core", default-features = true }` ao `Cargo.toml`.

### 2.2 Estado Móvel (`src/state.rs`)
- Integrar `db: Option<mandu_core::db::ManduDb>` ao `MobileState`.
- Ao varrer o cofre (`scan_vault`), indexar as notas e extrair as referências bibliográficas encontradas (`extract_reference_from_note`) para a base local.
- Adicionar campos de controle do modal de citação:
  - `show_citation_modal: bool`
  - `citation_query: String`
  - `citation_results: Vec<mandu_core::refs::ReferenceMd>`
  - `citation_filter_collections: bool`
  - `allowed_collections: Option<Vec<String>>`
- Métodos auxiliares:
  - `open_citation_picker(&mut self)`: lê o frontmatter da nota ativa, extrai `ref_collections`, inicializa filtro e lista de resultados.
  - `toggle_citation_filter(&mut self)`: alterna entre coleções permitidas e irrestrito.
  - `search_citations(&mut self, query: &str)`: filtro fuzzy por citekey ou título.
  - `insert_citation(&mut self, citekey: &str)`: anexa `@citekey` ao buffer da nota, marca `is_dirty = true` e fecha o seletor.
  - `close_citation_picker(&mut self)`: fecha o modal.
  - `get_references_map(&self) -> Option<HashMap<String, ReferenceMd>>`.

### 2.3 Componente de Pré-visualização (`src/components/preview.rs`)
- Integrar `mandu_core::preview::prepare_markdown_pipeline` antes de invocar `joaju::compile_markdown_to_html`.
- Propagar o mapa de referências para resolução de citações.

### 2.4 Componente Seletor de Citações (`src/components/citation_modal.rs`) e Barra de Ferramentas
- Adicionar botão de citação na barra de ferramentas (`[@]` / "Citação").
- Componente Dioxus `CitationModal` com campo de busca, alternador de filtro de coleções e lista tocável de referências com citekey e título.

## 3. Preservação de Manutenibilidade (Para Natasha)
- **Compartilhamento de Lógica de Domínio:**
  Natasha não precisará reimplementar regras de frontmatter, coleções ou pipelines de Markdown isoladamente em cada cliente: o motor reside em `mandu-core`.
- **Árvore de Decisões no Armazenamento:**
  O mobile suporta tanto armazenamento local (`storage-local` no SQLite do dispositivo) quanto integração remota; a preferência explícita é o funcionamento offline local primário.
- **Isolamento de Conexão com SQLite:**
  A estrutura `SharedDb` encapsula o `ManduDb` em `Arc<Mutex<...>>` provendo trait bounds limpos (`Debug`, `Clone`) para os sinais reativos do Dioxus sem propagar tipos de driver para a camada de visualização.

## 4. Validação e Quality Gate
- `cargo fmt --check`: aprovado sem discrepâncias.
- `cargo clippy --all-targets -- -D warnings`: 0 warnings, aprovado.
- `cargo test --test mobile_citation_and_pipeline_spec`: 4 testes aprovados (filtro por coleções, alternância de filtro, inserção de citação, expurgo de comentários e resolução de citação no preview, cancelamento e acionamento via toolbar).
- Todos os 72 testes da suíte de `mandu-mobile` passando.

## 5. Encerramento e Próximos Passos
Ticket concluído com êxito na Fase 9. Todas as funcionalidades implementadas e verificadas no cliente móvel Dioxus.
Segue para implementação no último cliente restante: `mandu-web` (Ticket #2).
