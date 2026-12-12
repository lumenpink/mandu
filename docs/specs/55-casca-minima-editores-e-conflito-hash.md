# Spec #55 + #56 — Casca mínima de editores e conflito por hash

- **Tickets:** `#55` (casca mínima: trait de storage + contrato de editor) e
  `#56` (regra de conflito: hash base + cópia de conflito), executados juntos
  por decisão da Lumen em 2026-12-12.
- **Origem:** SPEC-002 seção 2 e DISC-003 do ecossistema de arquivos Tulipa;
  ADR-004 (editores registrados por extensão/MIME numa casca única).
- **Escopo:** `crates/mandu-core` (módulo novo `shell`), `crates/mandu-tui`
  (`app.rs`, `editor.rs`), testes novos nos dois crates.
- **Fora de escopo, explicitamente:** storage Mocambo/WebDAV (#57), grade de
  planilhas (#61), decisão Syncthing/Git (#58). Nada aqui decide esses pontos;
  a casca nasce sobre storage local.

## Problema verificado no código

`TuiApp` (`crates/mandu-tui/src/app.rs`) é monolítico: abre nota com
`std::fs::read_to_string` e o autosave grava direto com `std::fs::write` em
`save_current_note`, sobrescrevendo sem regra de conflito. Não há trait de
storage nem contrato de editor; os renderizadores de bloco em `blocks.rs` são
embrião de renderização dentro do Markdown, não editores registrados.

## Desenho da casca (`mandu_core::shell`)

A casca é a única peça que fala com o armazenamento. Editor nenhum toca disco.

### Metadados e documento

- `DocumentMeta { name, mime }`: metadados mínimos. `DocumentMeta::from_path`
  deriva nome e MIME pela extensão (`md`/`markdown` → `text/markdown`,
  `txt` → `text/plain`, `csv` → `text/csv`, `xlsx` → MIME OOXML de planilha,
  resto → `application/octet-stream`). O mapa de MIME é só metadado; nenhum
  editor de CSV/XLSX entra neste marco.
- `Document { meta, bytes }`: a casca entrega bytes + metadados ao editor e
  recebe bytes de volta.

### Storage

```rust
pub trait Storage {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>>;
    fn write(&self, path: &Path, bytes: &[u8]) -> io::Result<()>;
    fn exists(&self, path: &Path) -> bool;
}
```

- `LocalStorage`: sistema de arquivos local (`std::fs`), sem criar diretórios
  pai (preserva o comportamento atual: gravar em diretório inexistente falha).
- `MemoryStorage`: mapa em memória com mutabilidade interior. Existe para
  provar, em teste, que casca e conflito funcionam sem disco — e é o molde do
  que um storage futuro precisa implementar. Não é cache de produção.

A chave do storage é `&Path` neste marco porque o único storage real é local.
Se o storage Mocambo (#57) precisar de outra chave, a troca é localizada na
trait e nos chamadores da casca; registrar isso como dívida conhecida, não
inventar abstração de chave antes de existir o segundo storage.

### Contrato de editor

```rust
pub trait DocumentEditor {
    fn descriptor(&self) -> EditorDescriptor;
    fn load(&mut self, document: Document) -> Result<(), EditorError>;
    fn content_bytes(&self) -> Vec<u8>;
    fn meta(&self) -> Option<&DocumentMeta>;
}
```

- `EditorDescriptor { id, extensions, mime_types }` com `accepts(&meta)` por
  extensão do nome ou por MIME. `EditorRegistry` guarda descritores
  registrados e resolve `find(&meta)`.
- O editor de Markdown atual (`mandu_tui::editor::Editor`) implementa o
  contrato: descritor `markdown` para `md`/`markdown`/`txt` e
  `text/markdown`/`text/plain`, `load` valida UTF-8 e carrega o buffer,
  `content_bytes` devolve o texto do buffer. O `TuiApp` registra esse
  descritor na casca ao nascer.
- Arquivo sem editor registrado não abre mais como Markdown por acidente:
  `open_note` mantém a nota atual intacta e avisa em `status_message`. É a
  única mudança de comportamento de abertura, e é o sentido de registrar por
  extensão/MIME (ADR-004). Notas `.md`/`.txt` seguem como antes.

### Sessão e salvamento

- `DocumentSession { path, meta, base_hash }`: ao abrir, a casca guarda o
  SHA-256 (hex) do conteúdo base. `base_hash = None` significa "o destino não
  existia (ou não foi aberto) nesta sessão".
- `EditorShell<S: Storage>` com `open` (lê, confere editor registrado, devolve
  `Document` + sessão), `open_new` (sessão sem base, para arquivo novo),
  `save` e `save_as`.
- SHA-256 via crate `sha2` (0.10, já presente no `Cargo.lock` como
  transitiva), não BLAKE3: a SPEC-002 pede SHA-256 explicitamente, e o hash
  da casca é o que um futuro ETag/`If-Match` do Mocambo compararia.

## Regra de conflito (#56)

Ao salvar, a casca relê o destino e compara o hash atual com o hash base:

1. Hash atual igual ao base (incluindo "não existia e continua não
   existindo"): grava no destino, atualiza o base para o hash do que foi
   gravado e devolve `SaveOutcome::Saved`. Atualizar o base é o que impede
   falso conflito no salvamento seguinte — inclusive porque os hooks de
   salvamento do Markdown mudam o timestamp `modified` a cada gravação.
2. Hash atual igual ao hash dos bytes que seriam gravados: o destino já tem
   exatamente este conteúdo (ex.: sincronia trouxe o mesmo texto); devolve
   `Saved` sem regravar e atualiza o base. Cópia de conflito aqui seria ruído.
3. Qualquer outra divergência — destino alterado por fora, apagado por fora,
   ou criado por fora onde a sessão esperava arquivo novo: **não sobrescreve**.
   Grava os bytes do editor numa cópia ao lado,
   `nome.conflito-AAAAMMDD-HHMM.ext` (hora local), e devolve
   `SaveOutcome::Conflict { path, conflict_path }`. Sem trava, sem merge.
   - Se a cópia daquele minuto já existir, sufixo `-2`, `-3`, … antes da
     extensão: cópia de conflito nunca sobrescreve outra cópia.
   - O base **não** é atualizado no conflito: o próximo salvamento continua
     comparando contra a base original, então nada passa a sobrescrever a
     versão externa em silêncio.
4. Erro de leitura que não é "não existe" (permissão, é diretório) ou erro de
   escrita: devolve `Err`, nada é gravado em lugar nenhum.

### Como a TUI reage

- Autosave com debounce existente continua igual (mesmo `check_autosave`,
  mesmo atraso), agora passando pela casca.
- Conflito é salvamento concluído na cópia: `is_dirty` limpa (senão o
  autosave criaria cópias em loop a cada ciclo), o feedback `[✓ Salvo]` não
  aparece, `status_message` nomeia a cópia e a barra de status mostra
  `[⚠ Conflito: nome.conflito-….md]` até um salvamento normal — inclusive
  sobrevivendo à troca de nota, para o aviso não sumir no save-on-switch. Antes, `status_message` nem era renderizada; o aviso precisa ser
  visível, como pede a SPEC-002 ("e avisa").
- Erro de escrita mantém `is_dirty` e não mostra `[✓ Salvo]` (antes o
  `check_autosave` marcava feedback mesmo com erro; correção registrada).
- Os hooks de salvamento do Markdown (frontmatter `modified`, newline POSIX)
  continuam no `TuiApp`, entre os bytes do editor e a casca: são política de
  nota do Mandu, não do storage nem do editor genérico. O buffer do editor
  não é reinicializado ao salvar, como hoje.
- `save_as` explícito (modal Salvar Como) é decisão da usuária de gravar
  naquele nome: a casca faz rebase para o conteúdo atual do destino escolhido
  e grava, preservando a semântica atual do Salvar Como (inclusive renomear
  `nova_nota.md`). Conflito protege contra mudança externa não vista, não
  contra escolha explícita de destino.
- Arquivo inicial ilegível como UTF-8 ou sem editor: editor abre vazio e
  `current_file` continua apontando para ele, como hoje, mas sem sessão com
  base — o primeiro salvamento cai na regra de conflito e preserva o original
  em vez de sobrescrevê-lo com buffer vazio, que era o comportamento anterior.
  Mudança deliberada e registrada: era perda de dado silenciosa.
- `open_note` em arquivo inexistente, ilegível ou sem editor mantém a nota
  atual intacta (como hoje) e agora avisa em `status_message`.

## Árvore de decisões para Natasha

- **Um PR só para #55 + #56:** a regra de conflito mora dentro do `save` da
  casca; separar em dois PRs criaria uma casca intermediária que salva sem
  proteção só para ser reescrita em seguida. Spec, testes e laudo cobrem os
  dois tickets; o fechamento registra laudo nos dois.
- **Casca no `mandu-core`, editor de Markdown na TUI:** a SPEC-002 pede trait
  de storage no core; o editor concreto depende de ratatui e fica na TUI,
  implementando o contrato do core. Grade futura (#61) entra do mesmo jeito.
- **Registro por descritor, não por fábrica de objetos:** neste marco só há um
  editor concreto, com lifetime da TUI. Descritor + `find` prova o registro
  por extensão/MIME sem `dyn` nem fábrica prematura; quando houver segundo
  editor, a fábrica nasce com caso real.
- **`current_file` continua existindo** ao lado da sessão, sincronizado pela
  casca, porque UI, exportação de PDF e testes já o usam. Se algo externo
  trocar `current_file` sem sessão correspondente, o salvamento trata o
  destino como base desconhecida (`None`): arquivo existente vira conflito,
  arquivo novo é criado. Nunca sobrescreve às cegas.
- **Alternativa descartada — trava/merge:** SPEC-002 decidiu cópia de
  conflito; uma usuária só mais a Blau. Trava criaria estado para limpar e
  merge de Markdown é problema maior que o conflito.
- **Alternativa descartada — hash BLAKE3 já presente:** o vault usa BLAKE3
  para índice interno, mas o contrato da casca é SHA-256 (SPEC-002, futuro
  ETag). Dois hashes com papéis distintos, documentados.

## Validação (DD-TDD)

- Regressão antes da refatoração: suíte atual de autosave/save-as rodada na
  `main` antes de qualquer mudança; testes novos escritos antes da
  implementação (vermelhos onde a casca ainda não existe).
- `crates/mandu-core/tests/shell_editor_contract_test.rs`: registro por
  extensão/MIME, abrir/salvar pela casca em `MemoryStorage` e
  `LocalStorage`, SHA-256 conhecido, conflito por alteração externa, por
  remoção externa e por criação externa, cópia sem sobrescrever cópia,
  segundo salvamento sem falso conflito, `save_as` explícito.
- `crates/mandu-tui/tests/tui_shell_conflict_test.rs`: Markdown passando pela
  casca sem mudar comportamento (abrir, salvar, frontmatter, debounce),
  conflito no salvamento manual e no autosave sem loop de cópias, aviso
  visível na barra de status, Salvar Como explícito, UTF-8 inválido e
  extensão sem editor preservando a nota atual.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` e
  `cargo test --all-targets` verdes; CI do PR verde antes do merge autorizado
  pela Lumen.

## Riscos residuais

- Janela TOCTOU entre reler o destino e gravar: sem trava (decisão da
  SPEC-002), uma escrita externa exatamente nessa janela ainda pode ser
  sobrescrita. A janela é de milissegundos e o Syncthing continua gerando as
  cópias dele por baixo; fechar isso pede escrita condicional do storage
  futuro (ETag/`If-Match` no #57).
- Chave de storage é `&Path` (ver acima); Mocambo pode pedir revisão da trait.
- Editor de Markdown é baseado em linhas: `load`/`content_bytes` normalizam
  a newline final do buffer, como o editor já fazia; os hooks restauram a
  newline POSIX ao gravar. Editores binários futuros recebem bytes exatos.

## Resultado da validação (2026-12-12, branch do #55)

- Baseline antes da refatoração, na `main`: `tui_autosave_test` (8 testes) e
  `tui_save_as_test` (2 testes) verdes.
- Testes novos vermelhos antes da implementação (casca inexistente) e verdes
  depois: `shell_editor_contract_test` (12 testes) e
  `tui_shell_conflict_test` (13 testes, incluindo erro de escrita mantendo
  `is_dirty` e criação de nota inicialmente inexistente).
- `cargo fmt --check` limpo; `cargo clippy --all-targets -- -D warnings` com
  exit 0 (avisos de manifesto pré-existentes sobre dependências não usadas
  não são do diff); `cargo test --all-targets` verde em todos os binários de
  teste do workspace; `cccp hygiene` aprovado.
