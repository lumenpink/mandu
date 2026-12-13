# Especificação Técnica: Feat #28 - Autosave, Sync Scroll em Split e CSS de Preview

## Contexto e Problema
A experiência no `mandu-mobile` (e por consequência no cliente `mandu-web`) apresentava três lacunas críticas:
1. **Ausência de Autosave:** Modificações feitas no editor exigiam clique manual no botão "Salvar". Caso o app fosse minimizado ou a usuária alternasse de contexto, o buffer em memória corria risco de perda.
2. **Renderização de Tabelas e Heredogramas:** Blocos especiais de tabelas (`table`) e heredogramas (`pedigree`) não estavam sendo visualizados corretamente. No caso dos diagramas e SVG gerados (com traços em preto pelo pedtools/graphviz), a exibição sobre o fundo escuro (`#121316`) do preview deixava os traços e textos invisíveis. Além disso, as tabelas não possuíam estilização acadêmica responsiva no preview HTML.
3. **Ausência de Rolagem Sincronizada em Tela Dividida:** No modo `ViewMode::Split`, rolar a área de edição não acompanhava proporcionalmente a prévia visual, prejudicando o fluxo de escrita comparativa.

## Arquitetura da Solução

### 1. Autosave com Debounce
- No componente `App` (`src/app.rs`), introduzimos um mecanismo assíncrono de debounce (1000ms) vinculado às alterações do buffer via `on_change`.
- Quando `buffer` é alterado, qualquer tarefa de autosave pendente é cancelada e uma nova é agendada para 1000ms.
- Ao expirar o temporizador, se `is_dirty` estiver ativo e houver uma nota ativa selecionada (`active_note.is_some()`), o método `save_current_note()` é disparado automaticamente de forma transparente.
- Multiplataforma: no ambiente nativo (Android/Linux), utiliza `tokio::time::sleep`; no ambiente WebAssembly (`mandu-web`), utiliza temporizador compatível `gloo_timers::future::TimeoutFuture`.

### 2. Estilização Completa e Contraste de Preview
- Em `src/components/preview.rs`, injetamos estilos CSS dedicados para os componentes produzidos pelo `joaju 0.2.0-dev.140`:
  - `.joaju-diagram-block`: container em fundo claro (`#ffffff`) com padding, bordas arredondadas e sombra suave, garantindo que diagramas SVG (heredogramas `pedigree`, química `chem`) tenham contraste legível de 100% independentemente do tema dark do app.
  - `.joaju-academic-table` e `table`: tipografia nítida, cabeçalhos destacados com linha sutil colorida (`#bd93f9`), espaçamento adequado e overflow horizontal automático (`.joaju-table-container`).
  - `.joaju-compile-error`: mensagem estilizada em caixa de alerta legível com fonte monoespaçada.

### 3. Rolagem Sincronizada (Sync Scroll)
- No modo `ViewMode::Split`, o textarea do editor (`id="note-editor-textarea"`) e o container de preview (`id="note-preview-container"`) são vinculados por um script de sincronização proporcional bidirecional.
- O cálculo da proporção baseia-se em `ratio = scrollTop / (scrollHeight - clientHeight)`, aplicando o mesmo ratio ao container oposto com guarda de reentrância (`isSyncing`) e `requestAnimationFrame` para evitar oscilações e loop de eventos.

## Para Natasha
Natasha, ao analisar esta implementação no futuro:
- O debounce foi definido em 1000ms para equilibrar segurança de persistência sem degradar a vida útil da memória flash em dispositivos Android móveis.
- O container `.joaju-diagram-block` usa fundo branco propositalmente porque os geradores de SVG de biologia e química médica emitem traçados vetoriais e anotações com `stroke="#000000"`, o que os torna ilegíveis em superfícies escuras caso o container não tenha fundo claro.

## Alternativas Descartadas
- *Autosave a cada caractere:* Descartado devido a I/O excessivo no disco e potenciais travamentos na UI em notas extensas.
- *Inverter cores do SVG via filtro CSS:* Descartado porque distorcia cores padrão de alelos em heredogramas e cores padronizadas de átomos em compostos químicos (ex: nitrogênio azul, oxigênio vermelho).

## Validação
- Testes unitários e de integração em `tests/mobile_autosave_scroll_and_preview_spec.rs` cobrindo renderização de tabelas e heredogramas, injeção de CSS de preview e persistência de autosave.
- Suíte completa de testes de `mandu-mobile` (`cargo test`) aprovada com 100% de sucesso.
- Verificação de compilação do cliente web (`mandu-web`) com paridade garantida.
- Conformidade estrita de formatação (`cargo fmt --check`) e ausência de warnings no linter (`cargo clippy --all-targets -- -D warnings`).
