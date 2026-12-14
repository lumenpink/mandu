# Spec #65 — Referências sobre a casca: base no Mocambo sem quebrar o vault local

- **Ticket:** `#67` (referências sobre a casca: base no Mocambo sem
  quebrar o vault local).
- **Base:** casca de editores (#55, `mandu_core::shell`), storage
  Mocambo/WebDAV (#57, `mandu_core::mocambo`), `refs.rs` extraindo
  wikilinks e referências de notas, contrato de referências v1 (#83).
- **Autorização:** expressa da Lumen em 2026-12-13 para resolver os
  tickets pendentes dos repos, com merge autorizado nesta frente.

## Problema

As referências nascem da varredura do vault local (`vault.rs`). Com a
ADR-006, a base vive no Mocambo com sync seletivo e o tatupeba escreve
as notas de referência via WebDAV: a origem das referências precisa
poder ser o storage da casca, sem quebrar o vault local isolado.

## Escopo fechado — o que entra

1. **`Storage::list`:** a trait da casca ganha listagem de um diretório
   (`Vec<ListEntry { path, is_dir }>`), com implementação para
   `LocalStorage` (disco), `MemoryStorage` (testes) e `MocamboStorage`
   (PROPFIND `Depth: 1` no `/dav`, parse das respostas do `dav-server`).
   Implementação própria de `Storage` sem listagem recebe o erro
   `Unsupported` do método padrão — nada quebra em silêncio.
2. **Coleta sobre a casca (core, `refs.rs`):**
   `load_reference_notes_from_storage(storage, dirs)` caminha os
   diretórios de referências (recursivo, subpastas livres como no
   contrato 3.1), lê os `.md` pelo storage, parseia como `Note` e
   devolve as notas + erros legíveis por caminho (falha barulhenta,
   sem derrubar a coleta inteira).
3. **Fiação na TUI:** com a feature `storage-mocambo` ligada e
   `[mocambo]` configurado, `new_with_vault` carrega também as notas de
   referência do Mocambo e constrói o `ReferenceIndex` sobre a união
   (local + casca), indexando o modelo enxuto no banco como já fazia.
   Sem Mocambo configurado — ou com ele inacessível — o vault local
   funciona sozinho e o motivo vai para a barra de status.

## Fora de escopo

- Sync seletivo/escrita de referências no Mocambo (é do tatupeba e do
  desenho do #58): aqui a casca é **origem de leitura** das referências.
- Ligar a feature `storage-mocambo` no binário padrão da Banca: a
  fiação compila atrás da feature, como o #57 deixou o storage.

## Aceite

- Testes novos do core: listagem (memória e disco), coleta recursiva
  sobre storage em memória com índice resolvendo, e parse do PROPFIND
  (feature `storage-mocambo`).
- Suíte existente verde, inclusive `mocambo_storage_test` com a feature.
- fmt e clippy limpos nos crates tocados.
