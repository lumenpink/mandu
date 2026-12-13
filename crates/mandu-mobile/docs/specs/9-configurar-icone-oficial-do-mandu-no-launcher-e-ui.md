# Especificação Técnica — Ticket #9

## feat(android): configurar icone oficial do mandu no launcher e UI

### 1. Objetivo
Garantir que a identidade visual oficial do Mandu seja exibida tanto no launcher do Android (substituindo o ícone padrão do robô do sistema) quanto no cabeçalho interno da aplicação móvel.

### 2. Causa Raiz
1. O arquivo `Dioxus.toml` não especificava a configuração de ícone (`bundle.icon` e `android.icon`). Com isso, a compilação do Dioxus CLI gerava o projeto Android com os assets genéricos do SDK (robô verde em `res/mipmap-*/ic_launcher.png`).
2. O script `scripts/package-apk.sh` apenas copiava o ícone para o diretório de metadados Fastlane e Pratilera, sem validar nem injetar os mipmaps no projeto Gradle intermediário gerado pelo Dioxus.
3. O componente de cabeçalho (`App` em `src/app.rs`) exibia apenas o botão do cofre e o título da nota ativa, sem exibir o logo/marca gráfica do Mandu.

### 3. Mudanças Previstas
1. **Configuração de Manifesto e Dioxus**:
   - Atualizar `Dioxus.toml` com `icon = ["assets/icon.png"]` tanto em `[bundle]` quanto em `[android]`.
2. **Empacotador Fail-Fast (`scripts/package-apk.sh`)**:
   - Validar estritamente que `assets/icon.png` existe e possui tamanho mínimo válido.
   - Injetar/substituir deterministicamente os arquivos `ic_launcher.png` e `ic_launcher_round.png` em todas as variantes de mipmap (`res/mipmap-*`) do projeto Gradle do Android gerado antes do `assembleRelease`.
3. **Interface do Usuário (`src/app.rs`)**:
   - Exibir o ícone do Mandu na barra superior (ao lado do botão do cofre).
   - Utilizar renderização resiliente (inline SVG ou asset resiliente) para garantir integridade mesmo se WebView local não resolver URLs relativas de assets.
4. **Testes Unitários e Mutação**:
   - Testar em `tests/mobile_packaging_and_metadata_test.rs` a obrigatoriedade da diretiva de ícone em `Dioxus.toml` e no `package-apk.sh`.
   - Testar em `tests/mobile_mutation_edge_cases_test.rs` cenários de ausência de ícone (fail-fast) e conferência de renderização no cabeçalho.

### 4. Decisões de Arquitetura e Rastreabilidade (Natasha)
1. **Injeção de Mipmaps no Build Gradle vs. Apenas Dioxus.toml**:
   - *Decisão*: Implementar tanto a declaração formal em `Dioxus.toml` (`bundle.icon` e `android.icon`) quanto a injeção determinística fail-fast via `package-apk.sh`.
   - *Motivo*: O Dioxus CLI 0.7 pode variar na sincronização de assets entre versões ou caches do Gradle. A injeção física direta em `res/mipmap-*/ic_launcher.png` e `ic_launcher_round.png` garante que em nenhuma hipótese o binário final distribuído pelo Pratilera carregue o asset genérico do Android.
   - *Alternativa descartada*: Confiar exclusivamente na compilação do `dx`. Descartado por ser opaco e gerar regressões silenciosas caso o template do Gradle mude.

2. **Renderização de Ícone na UI**:
   - *Decisão*: Renderizar `assets/icon.png` diretamente no container flex do cabeçalho de `src/app.rs`.
   - *Motivo*: O asset já está empacotado no diretório `assets/` e servido nativamente pelo WebView do Dioxus móvel sem overhead de rede.

### 5. Laudo de Resolução (Fase 9)
- Status: Concluído e aprovado no Quality Gate (Fase 8).
- Ícone oficial configurado em `Dioxus.toml`, injeção fail-fast em mipmaps implementada em `scripts/package-apk.sh` e renderização no cabeçalho em `src/app.rs`.

