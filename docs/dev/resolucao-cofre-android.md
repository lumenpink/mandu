# Resolução do cofre padrão no Android

Regra vigente de `resolve_default_vault_path()`
(`crates/mandu-mobile/src/state.rs`), destilada na faxina do
mandu#112 da spec herdada do antigo repo `mandu-mobile#20`.

No Android, o processo do app parte de um diretório de execução sem
permissão de escrita (raiz `/` ou caminho restrito), então caminho
relativo como `notes/` falha com `Permission denied`. A resolução do
cofre padrão segue esta ordem, e a primeira que se aplica vence:

1. Variável de ambiente `MANDU_VAULT`, se definida e não vazia.
2. Armazenamento interno do app: `/data/data/in.twolp.mandu/files/notes`
   ou `/data/user/0/in.twolp.mandu/files/notes`, quando o diretório
   pai existe.
3. `$HOME/notes`, quando `HOME` aponta para um diretório existente.
4. Fallback relativo `./notes`.

Ao inicializar ou trocar de cofre, o diretório é criado de forma
recursiva (`create_dir_all`). Falha de permissão nessa criação — e
qualquer erro de salvamento — aparece explicitamente na barra de
status (`Erro ao salvar: {detalhes}`); erro de I/O nunca é descartado
em silêncio com `let _ =`, porque foi assim que notas se perdiam sem
feedback no cliente móvel.

Comportamentos correlatos, no mesmo módulo de estado:

- A varredura do cofre é recursiva: notas em subpastas entram com o
  caminho relativo à raiz do cofre, e o modal de salvamento oferece
  as subpastas existentes como destino (criando a pasta ao salvar).
- Trocar de cofre zera buffer, nota ativa e marca de sujo **antes**
  do novo escaneamento: texto não salvo de um cofre nunca vaza para
  o cofre recém-aberto.
