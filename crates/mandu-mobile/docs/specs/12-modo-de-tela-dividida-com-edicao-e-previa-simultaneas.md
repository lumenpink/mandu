# Especificação Técnica — Ticket #12

## feat(mobile): modo de tela dividida com edicao e previa simultaneas

### 1. Objetivo
Disponibilizar a funcionalidade de tela dividida (`ViewMode::Split`) no Mandu Mobile, permitindo ao usuário digitar no `NoteEditor` e visualizar instantaneamente a renderização rica do Markdown no `NotePreview` lado a lado.

### 2. Causa Raiz
1. O enum `ViewMode` em `src/state.rs` possuía apenas duas variantes: `Editor` e `Preview`.
2. A barra superior em `src/app.rs` alternava unicamente entre esses dois estados com botões exclusivos, sem suporte a renderização simultânea de edição e prévia.

### 3. Mudanças Previstas
1. **Estado (`src/state.rs` e `src/lib.rs`)**:
   - Adicionar a variante `Split` ao enum `ViewMode`.
   - Garantir que `MobileState` preserve o estado sujo (`is_dirty`) e o buffer sincronizado em qualquer alternância de `view_mode`.
2. **Interface do Usuário (`src/app.rs`)**:
   - Adicionar botão seletor "Dividida" no cabeçalho.
   - Quando `view_mode == ViewMode::Split`:
     - Renderizar contêiner `split-container` com `flex-direction: row`, contendo `NoteEditor` na metade esquerda (com divisor sutil) e `NotePreview` na metade direita com rolagem vertical independente.
     - As atualizações de digitação no `NoteEditor` refletem imediatamente no buffer e acionam a renderização reativa do `NotePreview`.
3. **Decisões de Arquitetura (Natasha)**:
   - Divisão horizontal side-by-side (`50% / 50%` flex): foi priorizada em relação à divisão vertical (topo/baixo) porque teclados virtuais em dispositivos móveis ocupam a metade inferior da tela, o que inviabilizaria prévias empilhadas verticalmente.
   - O reaproveitamento dos componentes puros `NoteEditor` e `NotePreview` preserva as garantias de performance e isolamento de dependências.
4. **Testes Unitários e Mutação**:
   - Testar em `tests/mobile_components_test.rs` a alternância e consistência de estado em `ViewMode::Split`.
   - Adicionar teste de mutação em `tests/mobile_mutation_edge_cases_test.rs`.

### 5. Decisões de Refactor e Arquitetura (Natasha)
1. **Reaproveitamento de Componentes e Zero Duplicação**:
   - O modo split reutiliza exatamente os componentes existentes `NoteEditor` e `NotePreview`. Não foram criados subcomponentes duplicados, garantindo que qualquer melhoria de performance em markdown ou atalhos de toolbar beneficie imediatamente tanto o modo de edição única quanto a tela dividida.
2. **Rolagem Independente e Fronteira Flex**:
   - A coluna de preview possui `overflow-y: auto`, permitindo ler partes distintas do documento renderizado enquanto a coluna de edição permanece focada na linha atual.

### 6. Laudo de Resolução (Fase 9)
- Status: Concluído e aprovado no Quality Gate (Fase 8).
- Modo de tela dividida `ViewMode::Split` implementado com divisor side-by-side e sincronização reativa em tempo real entre editor e prévia.


