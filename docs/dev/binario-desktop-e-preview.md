# Binário desktop e regras de preview das cascas

Decisões vigentes do cliente desktop (`crates/mandu-gui`) e das
cascas Dioxus (mobile/web), destiladas na faxina do mandu#112 das
specs herdadas dos antigos repos `mandu-gui` (#2, #3, #7) e
`mandu-mobile` (#28).

## O binário desktop chama `mandu-desktop`

- O executável gráfico é `mandu-desktop` (`[[bin]] name =
  "mandu-desktop"` no `Cargo.toml` do `mandu-gui`), na convenção dos
  clientes desktop Linux. `mandu` puro é o cliente de terminal;
  confundir os dois nomes era a ambiguidade que a renomeação
  eliminou. Um alias `mandu-gui` pode apontar para o mesmo
  entrypoint por retrocompatibilidade.
- O binário embute a TUI (`mandu-tui`, leve e sem o compilador
  pesado em tempo de build) e despacha assim
  (`should_use_tui(force_tui, has_display)` em
  `crates/mandu-gui/src/lib.rs`):
  - flag `--tui`: abre a TUI embutida;
  - sem `DISPLAY` e sem `WAYLAND_DISPLAY` (SSH, servidor headless):
    cai para a TUI automaticamente, com aviso explicativo;
  - com servidor gráfico: abre a interface egui/eframe.

## Diagramas SVG têm fundo claro de propósito

Os geradores do Joaju (pedigree, chem e demais blocos científicos)
emitem traço e texto em preto (`stroke="black"`). Sobre o tema
escuro das cascas, o diagrama ficaria ilegível. Por isso, em todas
as cascas:

- desktop (egui): o bloco SVG renderiza de forma nativa via
  `egui_extras` (feature `svg`, loaders instalados na criação do
  app) dentro de container de fundo claro — nunca como PNG
  rasterizado na CPU, para preservar a nitidez em telas HiDPI; a
  URI do loader precisa terminar em `.svg` para o MIME vetorial ser
  reconhecido;
- mobile/web (HTML): o container `.joaju-diagram-block` tem fundo
  branco, padding e sombra suave. Inverter as cores do SVG via
  filtro CSS foi descartado: distorce cores padronizadas de alelos
  e de átomos (nitrogênio azul, oxigênio vermelho);
- tabelas no preview seguem o mesmo espírito acadêmico: grade com
  listras alternadas e cabeçalho destacado, nas duas cascas.

## Autosave e rolagem no mobile

- O autosave do cliente móvel usa debounce de **1000 ms**: cada
  alteração do buffer cancela a tarefa pendente e agenda outra; ao
  expirar, salva se houver nota ativa e o buffer estiver sujo.
  Salvar a cada caractere foi descartado por I/O excessivo e desgaste
  da memória flash do aparelho. No WASM o temporizador é o
  `gloo_timers`; no nativo, `tokio::time::sleep`.
- No modo de tela dividida (`ViewMode::Split`), editor e preview têm
  rolagem sincronizada proporcional
  (`scrollTop / (scrollHeight - clientHeight)` aplicado ao outro
  container), com guarda de reentrância e `requestAnimationFrame`
  para não oscilar. A divisão é lado a lado, não empilhada: o
  teclado virtual ocupa a metade inferior da tela.
