# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed
- Conformidade do APK Android à versão canônica (gost#87, mandu#105): `package-apk.sh` deriva o `versionCode` do contador dev do `VERSION` via `scripts/check-apk-version.sh` (nada de código por data) e confere o APK gerado contra o `VERSION` do commit antes de sincronizar com a Pratilera, com fail-fast `ERR_VERSION_DIVERGENCE`. Spec em `docs/dev/versao-canonica-apk.md`.

### Changed
- Migrar as especificações permanentes de `docs/specs/` para `docs/dev/` e remover as specs efêmeras por ticket, conforme a GOSPLAN-005 (closes #94).
- Sincronizar versão estática de joaju-static para 0.2.0-dev.137+20261109.df2603d no build.rs e esteira CI (closes #44).

### Added
- Suporte a cartões visuais de lírica e motores joaju na TUI, com integração FFI e catálogo completo de componentes (closes #43).
- Formatação inline no preview (negrito, itálico, código), salvar como com sugestão e renumeração de listas (closes #42).

### Changed
- Consolidar binário mandu como aplicação direta de terminal e eliminar despachante (closes #41).

### Added
- Suporte a TUI in-process no binário mandu e exportação da biblioteca mandu-tui (closes #40).

### Fixed
- Correção de formatação rustfmt em shortcuts do modal de ajuda na TUI (closes #33).
- Persistir automaticamente nova_nota.md ao abrir pasta contendo indice.md (closes #17).

### Added
- Modal Sobre o Mandu na TUI e comando CLI mandu --version --all para diagnóstico de versões (closes #31).
- Atalho Salvar Como (Ctrl+Shift+S) com renomeação física de nova_nota.md na TUI (closes #18).
- Simplificação da barra de status e inclusão de modal de ajuda via Ctrl+H na TUI (closes #16).
- Adicionar job deploy-apk na esteira com container gost-ci-android, validacao de tamanho >= 1MB e publicacao no Cloudflare R2 (closes #15).

### Changed
- Fixar versão SemVer estrita de joaju-static no build.rs e remover alias latest (closes #32).
- Remoção de campo `permissions:` incompatível com Forgejo Actions (closes #22).

### Added
- Configuração de deploy contínuo do site estático `mandu.2lp.in` via Cloudflare Workers no pipeline unificado do Forgejo Actions (closes #20).
- Criação do site estático minimalista em `site/` (com `assets/style.css`, `assets/favicon.svg` e `_headers` com políticas de segurança) e suíte de testes de conformidade em `crates/mandu-cli` (closes #19).
- (build) otimizar tamanho de binarios com profile.release e habilitar linking estatico musl crt-static (closes #14).
- Inclusão da feature vendored no crate openssl para compilação estática de alvos musl multiarch e adição do guard success() no deploy do CI (closes #9).
- Execução hermética do job `test` dentro do contêiner `gost-ci-cross` e remoção de downloads dinâmicos (closes #8).
- Unificação das esteiras de testes e deploy da banca em um único arquivo canônico `.forgejo/workflows/ci.yml` com dependência estrita `needs: [test]` (closes #8).
- Atualização do padrão GOST para v1.5.0 incorporando diretrizes GOST-23 e GOST-24 (#8).
- Migração da esteira de publicação para imagem soberana no Docker Hub docker.io/lumenpink/gost-ci-cross:latest (closes #6).

### Added
- Criação das crates `mandu-server` (Axum REST API com SQLite FTS5, Joaju preview e IA) e `mandu-web` (Dioxus 0.7 Web WASM), além do desacoplamento da trait `VaultProvider` (Local vs Remoto) no `mandu-mobile` (closes #12).
- Esteira de publicação multi-arquitetura (.forgejo/workflows/release-banca.yaml) compilando no contêiner gost-ci-cross para linux-amd64, linux-arm64 e windows-amd64 com empacotamento, upload direto no Cloudflare R2 e rotação atômica com commit na Banca (closes #5).
- Inicialização do repositório em conformidade com o padrão GOST (`profiles/lumen.md`).
- Especificação arquitetural canônica em `SPEC.md` detalhando os princípios de escrita honesta, o padrão *HedgeDoc*, a integração com o *Joaju* e a migração de plugins do Obsidian.
- Workspace Cargo multi-crate com `mandu-core`, `mandu-tui` e `mandu-gui`.
- Núcleo `mandu-core` com schema SQLite in-memory (FTS5), hashing BLAKE3, linter POSIX, extrator de referências e stub do Joaju.
- Cascas iniciais `mandu-tui` (Ratatui/Crossterm) e `mandu-gui` (egui/eframe).
- Testes unitários e de integração de contrato com zero warnings e validação rigorosa de linters.
- Deploy de documentação configurado em `wrangler.jsonc` para `mandu.2lp.in` e registro no `catalog.json`.
- Scanner de cofre paralelo com Rayon e WalkDir capaz de processar milhares de notas em milissegundos ignorando diretórios ocultos.
- Parser determinístico de notas com extração de YAML Frontmatter (título, tags, datas), contagem de palavras e cálculo de hash BLAKE3.
- Indexação em lote no SQLite in-memory com suporte a Full-Text Search (FTS5) para busca instantânea de conteúdo acadêmico.
- Suíte de testes abrangente cobrindo casos de borda: quebras de linha CRLF, YAML malformatado, notas vazias e proteção contra travessia em pastas ocultas.
- Extração de referências bibliográficas (.md) em refs/@citekey.md com metadados estruturados (DOI, autores, ano, CSL/YAML).
- Grafo de conexões com suporte a links wiki [[nota]] e [[nota|apelido]], com rastreio de linha e snippet de contexto.
- Consultas relacionais rápidas para backlinks (links inversos) e outgoing links no SQLite in-memory.
- Motor de autocompletar fuzzy ultrarrápido em memória utilizando a biblioteca nucleo.
- Interface TUI HedgeDoc com os 3 modos de visualização (Escrita, Split, Leitura) implementada em mandu-tui.
- Diretriz estrita de zero teclas de função (F1-F12), com alternância de modos via Ctrl+Espaço ou toque na barra de status.
- Barra de status inferior de 1 linha tátil exibindo botões de ação, contagem de palavras e contador de backlinks em tempo real.
- Mapeamento ergonômico de atalhos Ctrl unificados para pesquisa (Ctrl+O), salvamento (Ctrl+S), exportação (Ctrl+D) e saída (Ctrl+Q).
- Interface gráfica GPU nativa (egui/eframe) com visualização HedgeDoc (Escrita, Split, Preview) implementada em mandu-gui.
- Renderizador de preview vetorial com suporte a blocos SVG e renderização Joaju/Typst.
- Barra de status inferior de 1 linha na GUI com botões clicáveis e paridade estrita com o layout de terminal.
- Paridade rigorosa de atalhos ergonômicos Ctrl e conformidade com zero teclas de função para compatibilidade e memória muscular unificada.
- Hooks de salvamento nativos no mandu-core com normalização de CRLF para POSIX (\n) e terminação estrita.
- Atualização e injeção determinística de timestamp modificado no YAML Frontmatter sem alterar dados ou comentários existentes.
- Geradores nativos de notas diárias (diario/YYYY-MM-DD.md) e notas únicas Zettelkasten com suporte a templates e idempotência.
- Compositor nativo de notas com extração atômica de seleções de texto para novas notas e substituição por links wiki.
- Loop interativo completo do terminal com crossterm em raw mode e restauração segura de tela.
- Paleta modal flutuante de busca rápida (Ctrl+O) com casamento fuzzy de notas em tempo real via nucleo.
- Integração de salvamento no buffer (Ctrl+S) persistindo em disco, acionando hooks de linter determinístico e indexando no SQLite.
- Indicador de edições pendentes ([●]) na barra de status inferior de 1 linha e consulta de backlinks em tempo real.
- Motor de visualização Joaju e Typst integrado no `mandu-core` com suporte a blocos de código com cercadura para diagramas, tabelas e árvores genealógicas (pedigree).
- Sistema de cache SQLite in-memory de blocos vetoriais SVG indexados deterministicamente por hash BLAKE3 para renderização instantânea.
- Pipeline de compilação e exportação direta de notas para PDF acadêmico (`Ctrl+D`) em conformidade com os modelos ABNT e UFSC.
- Ativação do atalho `Ctrl+D` no `mandu-tui` com feedback de exportação e status de arquivo gerado em tempo real.
- Runtime interativo completo do `mandu-gui` conectado com banco SQLite in-memory, scanner e motor de preview.
- Paleta modal flutuante de busca rápida (`Ctrl+O`) na interface gráfica com casamento fuzzy em tempo real via nucleo.
- Salvamento reativo (`Ctrl+S`) com hooks de linter determinístico, timestamp `modificado` e indicador de edições pendentes (`[●]`).
- Painel de visualização com renderização de segmentos estruturados Joaju e exportação direta para PDF acadêmico (`Ctrl+D`).
- Suporte a argumentos de linha de comando (`--vault` e arquivo Markdown posicional) via `clap`.
- Conformidade estrita com a diretriz de zero teclas de função (`F1`–`F12`) na GUI.
- Motor de autocompletar fuzzy em tempo real para citações bibliográficas (`@citekey`) e links internos (`[[nota]]`) integrado ao banco de dados SQLite.
- Modal flutuante de espreitar página/fichamento (Peek via `Ctrl+P`) implementado tanto no `mandu-tui` quanto no `mandu-gui` para visualização rápida de contexto sem perder a posição do cursor.
- Extração determinística de referências e wikilinks sob o cursor compartilhada via helper unificado `extract_peek_target` no `mandu-core`.
- Mecanismo de escape hatch (`Ctrl+E`) no `mandu-tui` com suspensão segura do terminal via raw mode do crossterm e transição transparente para o editor configurado em `$EDITOR` ou `nano`.
- Resolução automática zero-config do cofre padrão para o diretório de trabalho atual (`.`) quando `--vault` for omitido em ambos os executáveis `mandu-tui` e `mandu-gui`.
- Abertura automática inteligente do ponto de entrada inicial (`indice.md` ou `README.md`) quando nenhum arquivo for passado na linha de comando.
- Resolução dinâmica de caminhos de arquivos relativos informados em relação à raiz do cofre.
- Renderização dinâmica em tempo real do conteúdo formatado do Markdown e blocos Joaju/Typst no painel de visualização (Split e Leitura) no terminal e na interface gráfica.
- Navegação direta para notas e referências bibliográficas sob o cursor com o atalho `Ctrl+G` ("Go to link") no `mandu-tui` e `mandu-gui`.
- Ação imediata de abertura de notas no editor a partir da janela suspensa de Peek (`Ctrl+P`) pressionando a tecla `Enter`.
- Quebra automática de linha (*soft wrap*) no painel esquerdo de edição do terminal (`mandu-tui`) com `ratatui-textarea` e Ratatui 0.30 (`WrapMode::WordOrGlyph`), adaptando linhas longas à largura da janela sem mutar o texto subjacente.
- Renderização tipográfica rica no painel de visualização do `mandu-tui` e `mandu-gui`, substituindo o frontmatter bruto por cabeçalho/badge estilizado de metadados e colorindo com destaque links internos (`[[...]]`) e citações acadêmicas (`@citekey`).
- Numeração automática hierárquica de títulos (`# 1.`, `## 1.1.`, `### 1.1.1.`) configurável no Frontmatter (`numerar_titulos: true` ou `numbering: "1.1"`), preservando blocos de código e integrando à compilação Typst em PDF.
- Padronização canônica e universal de metadados no YAML Frontmatter em língua inglesa (`title`, `modified`, `type`, `tags`, `number_headings`, `origin`, `date`), atualizando geradores nativos e hooks de salvamento com tolerância retroativa a notas legadas.
- Documentação formal e aprofundada em `SPEC.md` e `docs/dev/gramatica-frontmatter-e-numeracao.md` sobre a gramática de metadados e o modelo não-destrutivo de numeração de títulos.
- Salvamento automático transparente (*autosave*) estilo Obsidian no `mandu-tui` e `mandu-gui` com debounce de inatividade (1.000 ms), disparando o pipeline seguro de normalização POSIX, injeção de `modified` e reindexação no SQLite in-memory.
- Persistência imediata compulsória em mudanças de contexto (*save-on-switch* e *save-on-exit*), salvando o buffer ativo antes de carregar novas notas via busca rápida (`Ctrl+O`), navegação de links (`Ctrl+G`), abertura na modal de Peek (`Enter`) e encerramento (`Ctrl+Q`).
- Feedback visual suave na barra de status inferior de 1 linha, exibindo indicador `[●]` durante a digitação e `[✓ Salvo]` temporariamente (por 2 segundos) após a persistência automática.
- Renderização rica e especializada de blocos Joaju e prévias de link na TUI (`mandu-tui::blocks`), com correção de alinhamento geométrico via `unicode-width`, bordas fechadas retas, tabelas tabulares formatadas, fichas clínicas estruturadas para heredogramas e separação arquitetural estrita que mantém o `joaju-core` agnóstico e desonerado de código de terminal (closes #16).
- Renderização tipográfica rica na TUI para blocos Joaju e Typst (fórmulas matemáticas com notação Unicode limpa, títulos de seções, listas estilizadas, tabelas tabulares e supressão de diretivas de compilação) e proteção estrita do buffer no editor do terminal, preservando frontmatter YAML e evitando sobrescrita concorrente no salvamento/autosave (closes #17).
- Suporte nativo a listas ordenadas auto-incrementais (`1. `, `2. `, `3. `...) no painel de visualização do terminal (`mandu-tui`) e da interface gráfica (`mandu-gui`), com cálculo dinâmico sequencial, destaque tipográfico do marcador numérico e reset automático em quebras de bloco (closes #18).
- Gramática universal e modular de numeração hierárquica de cabeçalhos configurável no frontmatter YAML via `number_type` ou `numbering` (com ativação automática de `number_headings`), suportando arábicos (`1`), alfabéticos minúsculos (`a`), maiúsculos (`A`), romanos minúsculos (`i`), maiúsculos (`I`) e supressão de nível (`_`) até o 6º nível hierárquico (closes #18).
- Regra determinística de herança de padrão para níveis hierárquicos não declarados (ex: `"1.1.a"` aplica `'a'` para H4 a H6) e repasse do padrão configurado para a diretiva `#set heading(numbering: "<pattern>")` na compilação Typst em PDF (closes #18).
- Suporte a cabeçalhos não-numerados avulsos (`#_`, `# _` e `{-}`) para seções especiais (Introdução, Conclusão, Referências, Anexos), com remoção limpa do marcador na visualização e preservação integral dos contadores das seções numeradas (closes #18).
- Substituição universal do atalho de alternância de modos de visualização para `Ctrl+T` tanto no `mandu-tui` quanto no `mandu-gui`, eliminando conflitos de sistema operacional (IME IBus/Fcitx com `Ctrl+Space`) e respeitando a política estrita de zero teclas Alt e ausência de atalhos conflitantes com `tmux`/`byobu` (`Ctrl+A`/`Ctrl+B`) (closes #19).
- Bloqueio e isolamento total contra inserção acidental de texto no buffer do editor do terminal (`mandu-tui`) durante a permanência no modo exclusivo de leitura (`ViewMode::Preview`) (closes #19).
- Blindagem e proteção estrita contra corrupção ou sobrescrita do arquivo em disco com zero bytes na rotina de exportação PDF (`export_current_note_pdf`) no `mandu-gui` quando o buffer em memória estiver vazio (closes #19).
- Rolagem vertical sincronizada (*synchronized scroll*) contínua entre o painel de edição e o painel de prévia no modo Split do `mandu-tui`, orientada pela fração de linha do cursor do editor e aplicada dinamicamente ao offset do widget `Paragraph` da prévia (closes #20).
- Sincronização proporcional de rolagem no `mandu-gui` entre o `ScrollArea` do editor e da prévia via `scroll_ratio` normalizado e persistência desacoplada da geometria vertical em `ctx.data()`, prevenindo loops de eco e trepidações (closes #20).
- Suporte a navegação autônoma por teclado (<kbd>Up</kbd>, <kbd>Down</kbd>, <kbd>PageUp</kbd>, <kbd>PageDown</kbd>, <kbd>Home</kbd>, <kbd>End</kbd>) e mouse wheel no modo exclusivo de leitura (`ViewMode::Preview`) na TUI, com retenção do percentual relativo ao alternar modos (closes #20).
- Despachante inteligente unificado `mandu` (`crates/mandu-cli`) com detecção automática de ambiente gráfico (`WAYLAND_DISPLAY` e `DISPLAY`) e direcionamento transparente para `mandu-gui` ou `mandu-tui`, suporte a flags de override (`--tui`, `--gui`), fallback automático gracioso caso o binário de destino esteja ausente e substituição atômica de processo no Unix (`exec`) (closes #3).
- Infraestrutura de publicação de binários na Banca (`https://banca.2lp.in/downloads/mandu/`) via workflow `.forgejo/workflows/release-banca.yaml`, compilando os três binários (`mandu`, `mandu-tui`, `mandu-gui`) com retenção de 5 estáveis e 10 nightlies sem dependência de releases do Codeberg (closes #21).
- Motor de atualização em `mandu-core::updater` e subcomandos `mandu update` e `mandu check-update` no despachante CLI, com seleção de canais (`stable`/`nightly`), travamento de versão (`--pin`/`--unpin`), substituição atômica com rollback e configuração hierárquica em `.mandu/config.toml` ou `~/.config/mandu/config.toml` (closes #21).
- Aplicativo móvel nativo Android em Dioxus 0.7 (`crates/mandu-mobile`) operando diretamente sobre cofres de notas locais (compatível com pastas sincronizadas via Syncthing), com caixa de digitação nativa touch, barra de ferramentas ergonômica sobre o teclado virtual (`[[ ]]`, `#`, `- [ ]`, `$`, etc.), visualização rica de Markdown/Joaju, estrutura de metadados Fastlane e script soberano de empacotamento/assinatura APK para a loja Pratilera (closes #4).





