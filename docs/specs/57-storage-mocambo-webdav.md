# Spec #57 — Storage Mocambo via WebDAV na casca de editores

- **Ticket:** `#57` (storage Mocambo/WebDAV depois da casca mínima #55/#56).
- **Origem:** SPEC-002 seção 2 e DISC-003 do ecossistema de arquivos Tulipa;
  ADR-003/004 (abrir do depósito e gravar de volta, editores numa casca única).
- **Escopo:** `crates/mandu-core` (módulo novo `mocambo`, seção `[mocambo]` na
  configuração, ajuste mínimo na regra de conflito da casca), testes novos,
  passo de CI para a feature.
- **Fora de escopo, explicitamente:** decisão Syncthing/Git (#58, da Lumen),
  grade de planilhas (#61), fiação da TUI/CLI para escolher o storage remoto
  (a casca já aceita qualquer `Storage`; a escolha na interface é marco
  próprio), listagem/busca no depósito (`/api/search` é do Mocambo, não da
  casca), cache offline.

## Problema verificado no código

A casca (#55/#56) só tem `LocalStorage` e `MemoryStorage`. Não há nenhuma
integração com Mocambo/WebDAV no Mandu: sincronia hoje é Syncthing/Git sobre
arquivos locais, e nenhum editor consegue abrir do depósito nem gravar de
volta.

## Servidor real (verificado no código do Mocambo, 2026-12-12)

- WebDAV em `/dav` via `dav-server` 0.11 (`DavHandler::builder()
  .strip_prefix("/dav")`) sobre `UserScopedFs`, que delega para `LocalFs` no
  espaço da identidade (`users/<user>/...`, mais `Compartilhados/<slug>/...`
  com ACL). GET, HEAD, PUT, PROPFIND, DELETE, MOVE são os do `dav-server`.
- Identidade: `Authorization: Bearer <token de serviço>` (escopo `rw` lê e
  escreve no WebDAV; token só-leitura é recusado no WebDAV) ou `Remote-User`
  do Authelia atrás de proxy confiável. Para o Mandu, o caminho é o token de
  serviço: o Mandu roda na máquina da usuária, fora do proxy do Authelia.
- **ETag/If-Match existe de verdade:** o `LocalFs` gera ETag
  `inode-tamanho-mtime(µs)` em hex; GET/HEAD/PUT devolvem o header `ETag`; o
  PUT avalia `If-Match`/`If-None-Match` (`conditional::http_if_match`) e
  responde **412 Precondition Failed** sem gravar quando a condição falha.
  Isso fecha a janela TOCTOU registrada como risco residual na spec #55.
  Ressalva: o ETag não é hash de conteúdo — uma escrita externa com mesmo
  tamanho dentro do mesmo microssegundo de mtime passaria; a regra de hash
  base da casca continua sendo a proteção principal, o ETag fecha a janela
  entre reler e gravar.
- PUT em diretório pai inexistente falha (409 do `dav-server`); o storage não
  cria coleções, espelhando o `LocalStorage`, que não cria diretórios pai.

## Desenho (`mandu_core::mocambo`, feature `storage-mocambo`)

### Transporte

- `ureq` 3.4 com `platform-verifier`, o mesmo padrão do cccp/gossnab:
  verificação TLS estrita contra o repositório do sistema (funciona atrás de
  proxy de egresso com CA local), sem fallback inseguro e sem OpenSSL
  (spec #34 continua valendo). É a primeira dependência HTTP do Mandu; antes
  só havia `curl` invocado pela CLI para atualização.
- Feature `storage-mocambo`, **fora do default**: os binários da Banca
  (musl estático multiarch, windows-gnu) não ganham pilha TLS neste marco, e
  quem compila com a feature ganha o storage. A CI passa a rodar clippy e
  testes com `--all-features` para a feature não apodrecer sem cobertura.
  Ligar no default é decisão posterior, junto da fiação na interface.
- Redirects desligados (`max_redirects(0)`): 3xx vira erro claro em vez de
  seguir para outro host carregando o `Authorization` (atrás do Authelia, um
  redirect para a tela de login é sintoma de token ausente/recusado).
- Proxy do ambiente é respeitado (o `ureq` lê `https_proxy`/`http_proxy`),
  o que permite alcançar instância só-VPN por túnel, como a base da Blau.
- Timeout global configurável (padrão 30 s): offline falha rápido e com erro
  claro, nunca como "salvo".

### Configuração e autenticação

- Seção `[mocambo]` no `config.toml` do Mandu: `url` (base, ex.
  `https://mocambo.lohn.in`), `root` (prefixo dentro do espaço da identidade,
  ex. `Drive/Notas`; vazio = raiz do espaço), `token_env` (nome da variável
  de ambiente que guarda o token; padrão `MANDU_MOCAMBO_TOKEN`),
  `timeout_secs`.
- **O token nunca vai para o arquivo de configuração nem para o código**: só
  é lido da variável de ambiente nomeada, na construção do storage. Sem
  token, a construção falha com erro que nomeia a variável que falta.
  `Debug` do storage e da configuração resolvida redige o token.
- Variáveis `MANDU_MOCAMBO_URL` e `MANDU_MOCAMBO_ROOT` sobrescrevem o arquivo
  (útil para testar outra instância sem editar config).
- `MocamboStorage::from_config(&ManduConfig)` e `::from_env()` constroem a
  partir dessas fontes; `MocamboStorage::new(url, root, token)` é o
  construtor direto (testes, fiação futura).

### Mapeamento de caminho

- A chave da trait continua `&Path`, agora **relativa à raiz configurada**:
  `nota.md` com `root = "Drive/Notas"` vira `PUT /dav/Drive/Notas/nota.md`.
  Caminho absoluto ou com `..` é recusado com `InvalidInput` — o storage não
  escapa da raiz configurada nem adivinha tradução de caminho local.
- Cada segmento é percent-encoded em UTF-8 (espaço, `#`, `?`, `%`, acentos),
  então nome de nota com espaço e acento funciona sem quebrar a URL.

### Operações e erros

- `read`: GET. 404 → `NotFound` (é o "não existe" do contrato da casca).
- `exists`: HEAD. 200 → `true`, 404 → `false`. Erro de rede/autenticação →
  `false` sem registrar ausência (a trait devolve `bool`; quem precisa do
  erro é o `read`/`write` seguinte, que falha com a causa).
- `write`: PUT com os bytes. 200/201/204 → ok.
- 401/403 → `PermissionDenied` com mensagem que aponta token/escopo.
  409 (pai inexistente) e demais status → erro com status e caminho.
  Falha de transporte (DNS, conexão, timeout, TLS) → erro "Mocambo
  inacessível" com a causa; a casca propaga `Err`, o editor mantém `dirty` e
  nada mostra `[✓ Salvo]` — comportamento offline é falhar claro, sem fila
  nem cache silencioso neste marco.
- Nenhuma mensagem de erro contém o token.

### Escrita condicional e conflito (fecha o TOCTOU da spec #55)

- O storage guarda, por caminho, o último ETag visto (de GET/HEAD/PUT) ou a
  ausência conhecida (404). Como a casca sempre relê o destino antes de
  gravar, o ETag em cache é o do conteúdo que a regra de hash acabou de
  conferir.
- `write` envia `If-Match: <etag>` quando há ETag conhecido e
  `If-None-Match: *` quando a ausência é conhecida. Sem conhecimento prévio
  (gravação direta sem leitura), grava sem condição, como o `LocalStorage`.
- 412 → `io::ErrorKind::AlreadyExists`, que passa a ser o sinal contratual da
  trait: "o destino mudou entre a leitura e a escrita; nada foi gravado".
  `LocalStorage`/`MemoryStorage` nunca o produzem.
- A casca (`EditorShell::save_at`) trata esse sinal: em vez de propagar erro,
  grava a cópia de conflito ao lado e devolve `SaveOutcome::Conflict`, igual
  à divergência detectada pelo hash. A cópia também é escrita condicional
  (ausência conferida por `exists`); se ela também colidir, tenta o próximo
  sufixo (`-2`, `-3`, …) em vez de sobrescrever ou falhar.
- O hash base SHA-256 da `DocumentSession` continua mandando: ETag é a trava
  da janela final, não substitui a regra de conflito.

## Árvore de decisões para Natasha

- **Feature fora do default:** a Banca publica musl estático e windows-gnu;
  enfiar TLS no binário padrão sem fiação na interface arrisca a esteira de
  release por código que ninguém alcança ainda. CI com `--all-features`
  mantém o código honesto até a fiação decidir o default.
- **`ureq` + platform-verifier, não reqwest:** é o padrão já pago no
  cccp/gossnab (síncrono, sem runtime async no core, CA do sistema). Reqwest
  traria tokio para dentro do `mandu-core` sem necessidade: a trait é síncrona.
- **Token só por variável de ambiente:** arquivo de configuração é
  sincronizado, versionado e colado em ticket; segredo nele vaza. O config
  guarda só o *nome* da variável.
- **Sinal de conflito como `ErrorKind::AlreadyExists`:** a trait devolve
  `io::Result` desde o #55; inventar tipo de erro novo mexeria em todos os
  chamadores. O kind é documentado no contrato da trait e só o storage
  condicional o produz.
- **Sem cache offline/fila de escrita:** offline neste marco é erro claro com
  buffer intacto. Fila de sincronia é desenho próprio (e esbarra na decisão
  #58); fingir salvamento seria perda de dado silenciosa.
- **Caminho relativo à raiz, absoluto recusado:** traduzir caminho absoluto
  local para o depósito seria adivinhação; quem fiar a interface passa
  caminho relativo ao cofre remoto.

## Validação (DD-TDD)

- Testes novos escritos antes da implementação (vermelhos onde o módulo não
  existe): `crates/mandu-core/tests/mocambo_storage_test.rs` com servidor HTTP
  local de teste (std `TcpListener`) que reproduz a semântica verificada do
  Mocambo — GET/HEAD/PUT, ETag, `If-Match`/`If-None-Match` com 412, 401 sem
  token, 404 — cobrindo: leitura/escrita/existência, caminho com espaço e
  acento, raiz configurada, absoluto/`..` recusados, token ausente na
  construção, erro de autenticação, servidor fora do ar (offline), escrita
  condicional fechando TOCTOU (mudança externa entre reler e gravar vira
  cópia de conflito pela casca, sem sobrescrever), criação condicional,
  cópia de conflito sem sobrescrever cópia.
- Verificação ao vivo contra `mocambo.lohn.in` (túnel Tailscale): arquivo de
  teste claramente nomeado, PUT/GET/HEAD/ETag/If-Match/412/DELETE, removido
  depois. O token da Blau vive no cofre e não entra no Mandu; a verificação
  ao vivo prova o comportamento do servidor que o storage pressupõe, e o
  storage em si é provado contra o servidor de teste local com a mesma
  semântica. Declarar no laudo o que foi e o que não foi verificado ao vivo.
- `cargo fmt --check`, `cargo clippy --all-targets --all-features --
  -D warnings`, `cargo test --all-targets` e `cargo test -p mandu-core
  --features storage-mocambo` verdes; CI do PR verde antes do merge autorizado
  pela Lumen.

## Riscos residuais

- ETag do `LocalFs` não é hash: colisão teórica com mesmo tamanho e mesmo
  mtime em microssegundo. A regra de hash base cobre tudo fora da janela
  final de milissegundos.
- Sem fiação na TUI/CLI neste marco: o storage existe e é testado, mas a
  usuária ainda não abre nota do Mocambo pela interface. É o próximo marco
  natural, junto de decidir o default da feature.
- `exists` devolve `false` em erro de rede (limite da trait `bool`): a cópia
  de conflito pode tentar um nome ocupado, mas a escrita condicional impede
  sobrescrever; o erro real aparece no `read`/`write`.
- Instância atrás de Authelia sem exceção para token de serviço responde
  redirect/401: o erro é claro, mas a configuração do servidor é da Lumen
  (tulipa-infra fora de alcance da Blau).

## Resultado da validação (2026-12-12, branch do #57)

- `mocambo_storage_test`: 13 testes verdes contra servidor HTTP local com a
  semântica do Mocambo (GET/HEAD/PUT, ETag, 412, 401, 404), incluindo a
  janela TOCTOU atravessando a casca e criação condicional.
- Suíte do `mandu-core` com `--features storage-mocambo` verde;
  `cargo clippy --all-targets --all-features -- -D warnings` exit 0 (avisos
  de manifesto pré-existentes, fora do diff); `cargo fmt --check` limpo.
- **Verificação ao vivo contra `mocambo.lohn.in`** (túnel Tailscale, token de
  serviço da Blau via cofre, arquivo `mandu57-teste-webdav-apagar.txt`
  apagado ao final): PUT novo 201 com ETag `inode-tamanho-mtime`; GET/HEAD
  200 com o mesmo ETag; PUT com `If-Match` velho → **412 sem gravar** (GET
  seguinte confirmou conteúdo intacto); PUT com `If-Match` atual → 204 com
  ETag novo; PUT com `If-None-Match: *` em existente → 412; GET sem token →
  401; DELETE 204 e GET seguinte 404. Ou seja: toda a semântica que o
  storage pressupõe existe no servidor real.
- **Não verificado ao vivo:** o binário do Mandu falando com o Mocambo real —
  o token da Blau vive no cofre e não entra no Mandu; quem usar configura o
  próprio token de serviço na variável de ambiente. O storage em si é
  provado contra o servidor de teste local com a mesma semântica, e o
  servidor real foi provado ao vivo nos mesmos verbos e condições.
- Suíte completa do workspace (`cargo test --all-targets`): 42 binários de
  teste verdes na primeira rodada. Rodada repetida expôs poluição
  pré-existente fora deste diff: `test_tui_autosave_without_file_buffer`
  grava `nova_nota.md` no CWD do crate e, na segunda rodada, o arquivo
  existente vira conflito pela regra do #56. Limpo o resíduo, 8/8 verde.
  CI roda em checkout limpo; corrigir o isolamento desse teste é ticket
  próprio, não deste marco.
