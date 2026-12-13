# Especificação Técnica — Expor Busca de Referências e Pipeline Joaju (Ticket #2)

## 1. Contexto e Motivação
O `mandu-server` provê a API REST e de sincronização para o ecossistema Mandu, atendendo especialmente o frontend web (`mandu-web`) e potenciais integrações remotas.
Com a introdução das coleções Zotero/Tatupeba e do pipeline canônico Joaju no `mandu-core`, o servidor precisa expor rotas para:
1. Listagem e busca filtrada de referências bibliográficas do cofre por texto e coleções.
2. Pré-processamento centralizado de Markdown bruto aplicando a esteira Joaju (citações, bibliografia, comentários, callouts, realces e wikilinks).

## 2. Contratos da API REST

### 2.1 Consulta de Referências: `GET /api/references`
- **Query Parameters:**
  - `q`: string de busca textual / fuzzy (opcional).
  - `collections`: lista de coleções separadas por vírgula (opcional). Ex: `collections=Tese%20Doutorado,Artigo`.
- **Resposta (200 OK):**
  ```json
  [
    {
      "citekey": "silva2024",
      "title": "Fisiologia Respiratória",
      "note_path": "refs/silva2024.md",
      "doi": "10.1000/182",
      "authors_json": "Silva, João",
      "year": 2024,
      "collections": ["Tese Doutorado"]
    }
  ]
  ```

### 2.2 Pré-Processamento Joaju: `POST /api/pipeline/preprocess`
- **Request Body:**
  ```json
  {
    "markdown": "Texto com %%comentário%%, ==realce== e @silva2024."
  }
  ```
- **Resposta (200 OK):**
  ```json
  {
    "markdown": "Texto com <mark>realce</mark> e (SILVA, 2024).\n\n## Referências\n- Silva, João (2024). Fisiologia Respiratória."
  }
  ```

## 3. Preservação de Manutenibilidade (Para Natasha)
- **Por que a rota `/api/pipeline/preprocess` existe se o WebAssembly compila o core?**
  Clientes sem suporte completo a WASM ou navegadores restritos podem delegar o pré-processamento pesado ao servidor centralizado.
- **Normalização de coleções:**
  O parâmetro `collections` é processado tratando espaços em branco e vírgulas para evitar inconsistências em chamadas REST externas.

## 4. Validação e Quality Gate (Fase 8)
- `cargo fmt --check`: Aprovado com zero divergências.
- `cargo clippy --all-targets -- -D warnings`: Aprovado sem nenhum alerta no servidor.
- `cargo test --test server_api_test`: 8 testes aprovados cobrindo rotas CRUD, health, config, `/api/references`, `/api/pipeline/preprocess` e casos de mutação.

## 5. Laudo de Fechamento (Fase 9)
- **Status:** Concluído e aprovado.
- **Resultado:** Implementadas as rotas `GET /api/references` com suporte a busca textual e filtros de coleções e `POST /api/pipeline/preprocess` aplicando a esteira canônica Joaju com `prepare_markdown_pipeline`. Indexação automática de referências integrada ao servidor.
