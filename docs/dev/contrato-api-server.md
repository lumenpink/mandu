# Contrato da API REST do mandu-server

Contrato permanente das rotas de referências e de pipeline do
`crates/mandu-server` (Axum). Destilado na faxina do mandu#112 da spec
herdada do antigo repo `mandu-server#2`; o restante das rotas (health,
config, árvore de notas e CRUD) está descrito no próprio código
(`crates/mandu-server/src/routes.rs`).

## `GET /api/references`

Lista e busca referências bibliográficas do cofre indexadas no SQLite
do servidor.

- **Query params:**
  - `q`: busca textual/fuzzy por citekey ou título (opcional).
  - `collections`: coleções separadas por vírgula (opcional). A
    normalização trata espaços em branco ao redor de cada item, para
    tolerar chamadas REST externas inconsistentes.
- **Resposta (200):** array JSON de referências, cada item com
  `citekey`, `title`, `note_path`, `doi`, `authors_json`, `year` e
  `collections`.
- A indexação respeita o diretório customizado de referências do cofre
  (`[references] dir` do `ManduConfig`, lido de forma hierárquica na
  abertura do estado e a cada salvamento de nota), conforme o contrato
  de referências (`docs/contrato-referencias-bibliograficas.md`).

## `POST /api/pipeline/preprocess`

Pré-processamento centralizado de Markdown bruto pela esteira Joaju
(`prepare_markdown_pipeline`): resolve citações e monta a seção de
referências, expurga comentários `%%...%%`, converte realces
`==...==` e trata callouts e wikilinks.

- **Corpo:** `{ "markdown": "..." }`.
- **Resposta (200):** `{ "markdown": "..." }` com o texto processado.

A rota existe para clientes sem suporte completo a WASM ou em
navegadores restritos, que delegam o pré-processamento ao servidor em
vez de compilar o core localmente. Clientes capazes (desktop, TUI,
mobile, web) rodam a mesma esteira localmente; a paridade entre os
dois caminhos é requisito do contrato de referências.
