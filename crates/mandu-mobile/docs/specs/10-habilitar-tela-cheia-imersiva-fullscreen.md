# Especificação Técnica — Ticket #10

## feat(android): habilitar tela cheia imersiva fullscreen

### 1. Objetivo
Garantir que o Mandu Mobile abra em modo de tela cheia imersiva no Android (edge-to-edge), ocultando barras de sistema (status bar e navigation bar) e expandindo a área útil de digitação e leitura.

### 2. Causa Raiz
1. O arquivo `android/MainActivity.kt` herdava de `WryActivity()` sem customizar o ciclo de vida da Activity nem configurar insets do sistema.
2. O contêiner raiz da UI em `src/app.rs` utilizava `height: 100vh`, que em navegadores móveis e webviews do Android sofre instabilidade de dimensão ao lidar com teclados virtuais e recortes de tela (notches).

### 3. Mudanças Previstas
1. **MainActivity Android (`android/MainActivity.kt`)**:
   - Sobrescrever `onCreate(savedInstanceState: Bundle?)`.
   - Chamar `WindowCompat.setDecorFitsSystemWindows(window, false)` para desacoplar a janela das barras do sistema.
   - Configurar `WindowInsetsControllerCompat` para ocultar `WindowInsetsCompat.Type.systemBars()`.
   - Definir `systemBarsBehavior` como `BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE` (modo imersivo persistente).
2. **Estilo Raiz da Aplicação (`src/app.rs`)**:
   - Atualizar contêiner `.mandu-app` para `height: 100dvh; min-height: 100dvh; position: fixed; inset: 0;`.
3. **Decisões de Arquitetura (Natasha)**:
   - O uso de `WindowInsetsControllerCompat` é a API oficial e moderna recomendada pelo Google para Android API 26 a 34+, substituindo flags depreciadas de `SYSTEM_UI_FLAG_FULLSCREEN`.
   - O modo `BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE` garante que a usuária ainda consiga acessar gestos do sistema Android deslizando a borda da tela sem quebrar a imersão do editor de notas.
4. **Testes Unitários e Mutação**:
   - Validar em `tests/mobile_packaging_and_metadata_test.rs` que `android/MainActivity.kt` declara o modo imersivo e esconde as barras de sistema.
   - Validar em `tests/mobile_packaging_and_metadata_test.rs` que `src/app.rs` utiliza `100dvh` e `inset: 0`.
   - Adicionar teste de mutação em `tests/mobile_mutation_edge_cases_test.rs`.

### 5. Decisões de Refactor e Arquitetura (Natasha)
1. **Evitar Flags Obsoletas do Android**:
   - Em versões legadas de Android, usava-se `SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN` e `SYSTEM_UI_FLAG_HIDE_NAVIGATION`. Ambas foram depreciadas na API 30. A utilização de `WindowInsetsControllerCompat` mantém total retrocompatibilidade e atende diretamente do Android 8.0 (API 26) ao Android 14+ (API 34).
2. **Estilo CSS `height: 100dvh` vs `100vh`**:
   - `100vh` não considera dynamic viewports em dispositivos móveis, gerando barras de rolagem artificiais ou cortes sob a barra de navegação virtual. O uso de `100dvh` com `position: fixed; inset: 0` assegura preenchimento estrito da viewport em qualquer orientação.

### 6. Laudo de Resolução (Fase 9)
- Status: Concluído e aprovado no Quality Gate (Fase 8).
- Modo imersivo ativado com `WindowInsetsControllerCompat` em `android/MainActivity.kt` e estilo de viewport atualizado para `100dvh` / `fixed; inset: 0` em `src/app.rs`.


