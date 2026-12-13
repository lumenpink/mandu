# Histórico dos repos separados do Mandu

Documento gerado na reunificação dos repos separados no monorepo `lumen/mandu` (ticket mandu#72, decisão da Lumen em 2026-12-13).

O Mandu se partiu em cinco repos na Gambi por tempo de compilação: `mandu` (core, TUI, CLI), `mandu-mobile`, `mandu-gui`, `mandu-server` e `mandu-web`. A reunificação traz os quatro repos separados para dentro deste workspace, com histórico Git preservado, em `crates/mandu-mobile`, `crates/mandu-gui`, `crates/mandu-server` e `crates/mandu-web`.

## Como ler as referências antigas

**Os números de ticket colidem entre repos.** Existe um #5 no mobile, um #5 na gui, um #5 no server e um #5 no web, e são coisas diferentes. A partir da reunificação, a referência canônica de qualquer ticket antigo é `repo#número` (por exemplo, `mandu-mobile#28`, `mandu-gui#7`, `mandu-web#2`). Um `#número` pelado em commit ou documento antigo só faz sentido junto do repo onde foi escrito; em commits importados, o contexto é o diretório do crate correspondente.

Os repos antigos não são apagados nesta etapa. O arquivamento, com README apontando para o monorepo, só acontece depois do merge da reunificação aprovado pela Lumen.

## Tickets abertos que permanecem no repo principal

Estes tickets já viviam em `lumen/mandu` e continuam aqui, sem mudança de número:

| Referência | Título | Estado |
|---|---|---|
| [mandu#67](https://gambi.2lp.in/lumen/mandu/issues/67) | Referências sobre a casca: base no Mocambo sem quebrar o vault local | aberto |
| [mandu#68](https://gambi.2lp.in/lumen/mandu/issues/68) | Core x UI: extrair serviço de aplicação do TuiApp (app.rs) | aberto |
| [mandu#69](https://gambi.2lp.in/lumen/mandu/issues/69) | Core x UI: parsing de blocos sai de blocks.rs para o core | aberto |
| [mandu#70](https://gambi.2lp.in/lumen/mandu/issues/70) | Core x UI: regra de lista do editor.rs vai para o core | aberto |
| [mandu#71](https://gambi.2lp.in/lumen/mandu/issues/71) | Compatibilidade total Obsidian + joaju-obsidian na base de conhecimento | aberto |
| [mandu#72](https://gambi.2lp.in/lumen/mandu/issues/72) | Reunificar repos separados (mobile, gui, server, web) no monorepo com histórico preservado | aberto |

## mandu-mobile → `crates/mandu-mobile`

Aplicativo Android em Dioxus 0.7. Parado em 27/11/2026, pinado em mandu-core dev.429 e joaju dev.140 na origem.

Total: 30 tickets, todos fechados na origem. Destino do código no monorepo: `crates/mandu-mobile`.

| Referência canônica | Título | Fechado em | Destino |
|---|---|---|---|
| [mandu-mobile#1](https://gambi.2lp.in/lumen/mandu-mobile/issues/1) | feat(mobile): inicializar repositorio mandu-mobile desacoplado com dioxus mobile | 2026-11-07 | `crates/mandu-mobile` |
| [mandu-mobile#2](https://gambi.2lp.in/lumen/mandu-mobile/issues/2) | fix(ci): corrigir caminho de compilacao apk e credenciais de registro | 2026-11-08 | `crates/mandu-mobile` |
| [mandu-mobile#3](https://gambi.2lp.in/lumen/mandu-mobile/issues/3) | fix(android): empacotar aarch64 e x86_64 com id in.twolp.mandu | 2026-11-09 | `crates/mandu-mobile` |
| [mandu-mobile#4](https://gambi.2lp.in/lumen/mandu-mobile/issues/4) | fix(android): corrigir resolucao de build.gradle.kts e package id | 2026-11-09 | `crates/mandu-mobile` |
| [mandu-mobile#5](https://gambi.2lp.in/lumen/mandu-mobile/issues/5) | fix(android): corrigir identifier no Dioxus.toml e selecao de release apk | 2026-11-10 | `crates/mandu-mobile` |
| [mandu-mobile#6](https://gambi.2lp.in/lumen/mandu-mobile/issues/6) | fix(android): escapar palavra reservada in no buildconfig kotlin | 2026-11-10 | `crates/mandu-mobile` |
| [mandu-mobile#7](https://gambi.2lp.in/lumen/mandu-mobile/issues/7) | fix(android): robustecer assinatura de apk e propriedades | 2026-11-10 | `crates/mandu-mobile` |
| [mandu-mobile#8](https://gambi.2lp.in/lumen/mandu-mobile/issues/8) | fix(android): restaurar versao dev canonica e fail-fast no packager | 2026-11-14 | `crates/mandu-mobile` |
| [mandu-mobile#9](https://gambi.2lp.in/lumen/mandu-mobile/issues/9) | feat(android): configurar icone oficial do mandu no launcher e UI | 2026-11-14 | `crates/mandu-mobile` |
| [mandu-mobile#10](https://gambi.2lp.in/lumen/mandu-mobile/issues/10) | feat(android): habilitar tela cheia imersiva fullscreen | 2026-11-14 | `crates/mandu-mobile` |
| [mandu-mobile#11](https://gambi.2lp.in/lumen/mandu-mobile/issues/11) | feat(mobile): modal de salvamento ao salvar sem nota ativa | 2026-11-14 | `crates/mandu-mobile` |
| [mandu-mobile#12](https://gambi.2lp.in/lumen/mandu-mobile/issues/12) | feat(mobile): modo de tela dividida com edicao e previa simultaneas | 2026-11-14 | `crates/mandu-mobile` |
| [mandu-mobile#13](https://gambi.2lp.in/lumen/mandu-mobile/issues/13) | feat(editor): sugestao de proximo numero e reordenacao de listas | 2026-11-14 | `crates/mandu-mobile` |
| [mandu-mobile#14](https://gambi.2lp.in/lumen/mandu-mobile/issues/14) | feat(vault): seletor e alternador de cofre no drawer | 2026-11-14 | `crates/mandu-mobile` |
| [mandu-mobile#15](https://gambi.2lp.in/lumen/mandu-mobile/issues/15) | fix: expurgar icones legados e robo android do apk | 2026-11-15 | `crates/mandu-mobile` |
| [mandu-mobile#16](https://gambi.2lp.in/lumen/mandu-mobile/issues/16) | perf(build): reabilitar sccache no empacotador android | 2026-11-15 | `crates/mandu-mobile` |
| [mandu-mobile#17](https://gambi.2lp.in/lumen/mandu-mobile/issues/17) | perf(packager): focar empacotamento em aarch64 e cache ssd | 2026-11-15 | `crates/mandu-mobile` |
| [mandu-mobile#18](https://gambi.2lp.in/lumen/mandu-mobile/issues/18) | perf(packager): focar empacotamento em aarch64 e cache ssd | 2026-11-15 | `crates/mandu-mobile` |
| [mandu-mobile#19](https://gambi.2lp.in/lumen/mandu-mobile/issues/19) | fix(ui): exibir icone oficial do mandu em base64 no canto superior direito | 2026-11-15 | `crates/mandu-mobile` |
| [mandu-mobile#20](https://gambi.2lp.in/lumen/mandu-mobile/issues/20) | fix(vault): resolver diretorio gravavel no android e permitir selecionar subpasta ao salvar | 2026-11-15 | `crates/mandu-mobile` |
| [mandu-mobile#21](https://gambi.2lp.in/lumen/mandu-mobile/issues/21) | feat(editor): adicionar botao de renumerar listas e automacao no enter e edicao | 2026-11-15 | `crates/mandu-mobile` |
| [mandu-mobile#22](https://gambi.2lp.in/lumen/mandu-mobile/issues/22) | fix(preview): renderizar blocos de codigo e figuras com suporte joaju | 2026-11-15 | `crates/mandu-mobile` |
| [mandu-mobile#23](https://gambi.2lp.in/lumen/mandu-mobile/issues/23) | feat(mobile): integrar mandu-core local e citation picker | 2026-11-19 | `crates/mandu-mobile` |
| [mandu-mobile#24](https://gambi.2lp.in/lumen/mandu-mobile/issues/24) | refactor(preview): simplificar compilacao html com joaju::compile_markdown_to_html | 2026-11-19 | `crates/mandu-mobile` |
| [mandu-mobile#25](https://gambi.2lp.in/lumen/mandu-mobile/issues/25) | feat(mobile): suportar diretorio de referencias em ManduConfig | 2026-11-20 | `crates/mandu-mobile` |
| [mandu-mobile#26](https://gambi.2lp.in/lumen/mandu-mobile/issues/26) | fix(deps): atualizar joaju para 0.2.0-dev.139 e expurgar path relativo | 2026-11-20 | `crates/mandu-mobile` |
| [mandu-mobile#27](https://gambi.2lp.in/lumen/mandu-mobile/issues/27) | fix(android): atualizar mandu-core e configurar linker | 2026-11-20 | `crates/mandu-mobile` |
| [mandu-mobile#28](https://gambi.2lp.in/lumen/mandu-mobile/issues/28) | feat(mobile): autosave, sync scroll em split e css de preview | 2026-11-22 | `crates/mandu-mobile` |
| [mandu-mobile#29](https://gambi.2lp.in/lumen/mandu-mobile/issues/29) | chore(gost): atualizar perfil lilya para 2.2.0 | 2026-11-27 | `crates/mandu-mobile` |
| [mandu-mobile#30](https://gambi.2lp.in/lumen/mandu-mobile/issues/30) | chore(gost): alinhar url do perfil lilya para 2.2.0 | 2026-11-27 | `crates/mandu-mobile` |

## mandu-gui → `crates/mandu-gui`

Interface desktop GPU em egui/eframe. Parado em 28/11/2026.

Total: 8 tickets, todos fechados na origem. Destino do código no monorepo: `crates/mandu-gui`.

| Referência canônica | Título | Fechado em | Destino |
|---|---|---|---|
| [mandu-gui#1](https://gambi.2lp.in/lumen/mandu-gui/issues/1) | feat(gui): inicializar repositorio mandu-gui desacoplado com egui eframe | 2026-11-07 | `crates/mandu-gui` |
| [mandu-gui#2](https://gambi.2lp.in/lumen/mandu-gui/issues/2) | feat(desktop): embutir tui e fallback headless no mandu-gui | 2026-11-09 | `crates/mandu-gui` |
| [mandu-gui#3](https://gambi.2lp.in/lumen/mandu-gui/issues/3) | feat(desktop): renomear binario para mandu-desktop | 2026-11-09 | `crates/mandu-gui` |
| [mandu-gui#4](https://gambi.2lp.in/lumen/mandu-gui/issues/4) | feat(gui): adotar pipeline joaju no preview e seletor ctrl+r | 2026-11-18 | `crates/mandu-gui` |
| [mandu-gui#5](https://gambi.2lp.in/lumen/mandu-gui/issues/5) | feat(gui): suportar diretorio de referencias em ManduConfig | 2026-11-20 | `crates/mandu-gui` |
| [mandu-gui#6](https://gambi.2lp.in/lumen/mandu-gui/issues/6) | fix(deps): atualizar mandu-core e mandu-tui e expurgar paths relativos | 2026-11-20 | `crates/mandu-gui` |
| [mandu-gui#7](https://gambi.2lp.in/lumen/mandu-gui/issues/7) | feat(preview): renderizar tabelas e blocos svg reais no preview egui | 2026-11-22 | `crates/mandu-gui` |
| [mandu-gui#8](https://gambi.2lp.in/lumen/mandu-gui/issues/8) | chore(repo): sincronizar Cargo.lock, .gost e .gitignore | 2026-11-28 | `crates/mandu-gui` |

## mandu-server → `crates/mandu-server`

Servidor HTTP REST (Axum) e daemon de sincronização. Parado em 27/11/2026.

Total: 6 tickets, todos fechados na origem. Destino do código no monorepo: `crates/mandu-server`.

| Referência canônica | Título | Fechado em | Destino |
|---|---|---|---|
| [mandu-server#1](https://gambi.2lp.in/lumen/mandu-server/issues/1) | feat(server): inicializar repositorio mandu-server desacoplado com axum | 2026-11-07 | `crates/mandu-server` |
| [mandu-server#2](https://gambi.2lp.in/lumen/mandu-server/issues/2) | feat(api): expor busca de referencias e pipeline joaju | 2026-11-18 | `crates/mandu-server` |
| [mandu-server#3](https://gambi.2lp.in/lumen/mandu-server/issues/3) | feat(server): suportar diretorio de referencias em ManduConfig | 2026-11-20 | `crates/mandu-server` |
| [mandu-server#4](https://gambi.2lp.in/lumen/mandu-server/issues/4) | fix(deps): atualizar mandu-core para 0.1.0-dev.421 e expurgar path relativo | 2026-11-20 | `crates/mandu-server` |
| [mandu-server#5](https://gambi.2lp.in/lumen/mandu-server/issues/5) | chore(gost): atualizar perfil lilya para 2.2.0 | 2026-11-27 | `crates/mandu-server` |
| [mandu-server#6](https://gambi.2lp.in/lumen/mandu-server/issues/6) | chore(gost): alinhar url do perfil lilya para 2.2.0 | 2026-11-27 | `crates/mandu-server` |

## mandu-web → `crates/mandu-web`

Cliente web Dioxus 0.7 em WASM; depende do crate mandu-mobile. Parado em 30/11/2026.

Total: 5 tickets, todos fechados na origem. Destino do código no monorepo: `crates/mandu-web`.

| Referência canônica | Título | Fechado em | Destino |
|---|---|---|---|
| [mandu-web#1](https://gambi.2lp.in/lumen/mandu-web/issues/1) | feat(web): inicializar repositorio mandu-web desacoplado com dioxus web | 2026-11-07 | `crates/mandu-web` |
| [mandu-web#2](https://gambi.2lp.in/lumen/mandu-web/issues/2) | feat(web): conectar citation picker e pipeline em wasm | 2026-11-19 | `crates/mandu-web` |
| [mandu-web#3](https://gambi.2lp.in/lumen/mandu-web/issues/3) | chore(gost): atualizar perfil lilya para 2.2.0 | 2026-11-27 | `crates/mandu-web` |
| [mandu-web#4](https://gambi.2lp.in/lumen/mandu-web/issues/4) | chore(gost): alinhar url do perfil lilya para 2.2.0 | 2026-11-27 | `crates/mandu-web` |
| [mandu-web#5](https://gambi.2lp.in/lumen/mandu-web/issues/5) | fix: atualizar dependencia mandu-mobile para 0.1.0-dev.171 | 2026-12-01 | `crates/mandu-web` |

## Notas da importação

- Histórico Git preservado via importação em subtree: `git log` e `git blame` dentro de cada crate continuam contando a história do repo de origem.
- Arquivos raiz duplicados de cada repo separado (`.gost/`, `.rules/`, `.forgejo/`, `.cargo/`, README, LICENSE, `site/`, `CHANGELOG.md`, `Cargo.lock`, `VERSION`, `GOSTVER` e afins) foram descartados na importação em favor dos do repo principal; o detalhe por crate está no laudo do PR da reunificação.
- O que é específico de cada crate (`android/`, `Dioxus.toml`, `assets/`, `fastlane/`, `scripts/`, `docs/`, `tests/`) foi mantido dentro do diretório do crate.
- Dependências internas (`mandu-core`, `mandu-tui`, `mandu-mobile`) viraram path do workspace, aposentando os pins de versão antiga do registro local.
