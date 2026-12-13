# Especificação Técnica: Conectar Citation Picker e Pipeline em WASM (Ticket #2)

- **ID do Ticket:** #2
- **Status:** Em Andamento (DD-TDD Fase 3)
- **Autora:** Lumen
- **Alinhamento:** GOST 3.0.0 (Rust)

## 1. Contexto & Motivação
O cliente `mandu-web` compila o ecossistema Mandu para a web via WebAssembly (`wasm32-unknown-unknown`) e Dioxus 0.7 (`dioxus-web`).
Para garantir paridade total entre Desktop, Terminal, Mobile e Web:
1. O seletor de citações (`CitationModal`) e a ação de citação `[@]` da barra de ferramentas devem estar ativos no cliente web.
2. A esteira Joaju (`prepare_markdown_pipeline`) deve executar em WASM puro, resolvendo referências, expurgando comentários Obsidian (`%%...%%`) e formatando callouts e links sem dependência de drivers C (`libsqlite3-sys`).
3. Clientes auxiliares assíncronos (`fetch_server_references`, `preprocess_pipeline_remote`) são expostos para sincronização opcional com o `mandu-server` via `gloo-net`.

## 2. Decisões Arquiteturais

### 2.1 Desacoplamento WASM
- `mandu-core = { path = "../mandu/crates/mandu-core", default-features = false }` garante que o núcleo compile para `wasm32-unknown-unknown` sem drivers nativos ou I/O de disco.
- `mandu-mobile = { path = "../mandu-mobile", default-features = false }` provê os componentes Dioxus e o `MobileState` em memória.

### 2.2 Pipeline Local e Integração Remota
- Em `src/lib.rs`:
  - `prepare_markdown_pipeline_wasm(markdown: &str, references: Option<&HashMap<String, ReferenceMd>>) -> String` executa a esteira Joaju em runtime WebAssembly.
  - Funções cliente assíncronas para comunicação com `mandu-server` via `gloo-net`.

## 3. Preservação de Manutenibilidade (Para Natasha)
- **Zero Drivers C em WASM:**
  Natasha nunca verá falhas de linkagem de headers C (`stdio.h`, `sqlite3.c`) na compilação do WebAssembly, pois as flags de feature isolam rigorosamente o `storage-local`.
- **Paridade Declarativa:**
  A mesma interface `WebApp` / `App` funciona tanto no Android quanto na Web, garantindo que novos botões e seletores estejam automaticamente sincronizados.

## 4. Validação e Quality Gate
- `cargo check --target wasm32-unknown-unknown`: 100% aprovado sem erros de compilação ou dependências C.
- `cargo fmt --check`: 0 desvios de formatação.
- `cargo clippy --all-targets -- -D warnings`: 0 warnings.
- `cargo test --test web_citation_and_pipeline_spec`: 4 testes aprovados (esteira Joaju em WASM puro, integração de picker e inserção com `@citekey`, tratamento de notas sem frontmatter e buffers vazios).
- Suíte completa nativa (7 testes) passando.

## 5. Encerramento e Conclusão do Roadmap Geral
Ticket #2 concluído com êxito na Fase 9. Todas as interfaces e módulos do ecossistema Mandu (`mandu-core`, `mandu-tui`, `mandu-server`, `mandu-gui`, `mandu-mobile` e `mandu-web`) operam agora com suporte unificado a coleções de citações e esteira de renderização Joaju.
