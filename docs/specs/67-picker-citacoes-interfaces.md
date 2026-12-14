# Spec #67 — Picker de citações do contrato v1 nas interfaces

- **Ticket:** `#91` (ligar o picker de citações do contrato v1 nas
  interfaces gráfica, mobile e web).
- **Fonte:** `docs/contrato-referencias-bibliograficas.md` v1 (seções
  6.3 e 8) e `docs/specs/64-contrato-referencias-v1.md` (#83), que
  deixou os modais de GUI/mobile/web fora de escopo, consumindo a
  `CitationPicker` do core numa migração própria. É esta.
- **Autorização:** expressa da Lumen em 2026-12-14.

## Escopo fechado — o que entra

1. **Core — padrão de página do documento:** `CitationPicker` ganha
   `doc_hides_pages`. Com ele ligado, escolher extrato ou "sem
   extrato" nasce com `page_removed` (a sintaxe sai com `page=none`);
   restaurar a página no picker emite `page=auto`, fechando a
   precedência da seção 6.3 também na montagem, não só na
   renderização. Sem o padrão, nada muda.
2. **Core — conversões e filtro compartilhados:** as conversões
   `ReferenceMd` ↔ `Reference` que a TUI tinha privadas sobem para
   `mandu_core::refs` (`reference_md_from_reference`,
   `reference_from_md`), e `diagnostic_paths` reúne os caminhos das
   notas diagnosticadas: nota inválida pelo contrato não volta ao
   picker pelo índice enxuto legado, que inventaria citekey pelo nome
   do arquivo (contrato 1.3). Ela aparece só como diagnóstico.
3. **GUI (`mandu-gui`):** o modal vira os três passos da máquina do
   core — busca com filtro de coleções e diagnósticos visíveis no
   passo 1; extratos, campo de página e remover/restaurar página no
   passo 2; modo (simples / referência do extrato / direta) e forma
   narrativa no passo 3, com prévia da sintaxe. Teclas equivalentes
   às da TUI (Enter, Shift+Enter, Tab, Ctrl+P, Esc). Fontes iguais às
   da TUI: varredura do cofre via `ReferenceIndex` + índice enxuto do
   banco convertido, filtrado pelos diagnósticos.
4. **Mobile (`mandu-mobile`):** o estado guarda a máquina
   (`citation_picker`) e espelha resultados/filtro como a TUI; o
   componente do modal pinta os três passos com os mesmos eventos
   (buscar, alternar filtro, escolher referência/extrato, editar
   página, remover/restaurar página, modo, narrativa, voltar,
   inserir). Diagnósticos aparecem no passo 1 e no status ao abrir.
   A seleção é preservada pela citekey ao alternar o filtro.
5. **Web (`mandu-web`):** reaproveita o `App` do mobile, então o
   modal ligado no mobile é o modal da web; sem caminho próprio.
   Registrado em comentário no `WebApp`.
6. **TUI:** só passa a semear `doc_hides_pages` ao abrir o picker e
   a usar as conversões/filtro do core — comportamento visível igual,
   mais o padrão de página do documento.

## Fora de escopo

- Mudar o contrato ou a sintaxe da seção 6.
- Posição fina de cursor: os editores gráfico e mobile não expõem a
  posição do cursor de texto; a inserção segue o ponto que essas
  interfaces já usam para os demais trechos inseridos (fim do
  buffer), como declarado no ticket.
- Corrigir a compilação do `mandu-core` sem as features padrão
  (`service.rs` referencia `peek`/`Vault::scan`, ambos atrás de
  `storage-local`): defeito pré-existente da main, visível ao compilar
  `mandu-web` isolado; no workspace, a unificação de features mascara.

## Aceite

- Testes novos: padrão de página do documento no picker (core),
  fluxo completo com extrato/diagnóstico na GUI e no mobile, página
  oculta do documento no mobile.
- Suíte dos crates tocados verde no host (core, gui, mobile, tui).
- fmt e clippy limpos no código novo (avisos restantes são os
  pré-existentes da main).

## Ressalvas conhecidas (pré-existentes na main)

- `web_citation_and_pipeline_spec`: 2 testes falham na main e nesta
  branch, só no modo workspace — a unificação de features liga
  `storage-local` e a abertura do picker recarrega as referências do
  banco vazio, descartando as injetadas à mão pelo teste.
- `test_tui_autosave_without_file_buffer` é sensível a tempo sob
  carga paralela; passa isolado na main e nesta branch.
- Build Android/APK e WASM não verificados: os alvos não estão
  instalados neste ambiente. A web foi verificada no host pelo
  workspace (ver ressalva acima).
