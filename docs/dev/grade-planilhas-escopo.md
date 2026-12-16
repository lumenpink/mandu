# Spec #61 — Grade de planilhas, marco 2 da SPEC-002 (escopo fechado)

- **Ticket:** `#61` (grade de planilhas com lista fechada de escopo).
- **Origem:** SPEC-002 seção 4 e marco 2, DISC-002/DISC-003 do ecossistema
  de arquivos Tulipa. Autorização expressa da Lumen em 2026-12-12 para
  processar, compilar e testar este repositório para o #61.
- **Base pronta:** casca de editores (#55), conflito por hash (#56),
  storage Mocambo (#57) e a crate `joaju-planilhas` 0.1.0-dev.3 publicada
  só no registro local da Gambi (registry `lumen`), que entrega valores
  calculados, exibição pt-BR com agrupamento de milhares, schema CSV e
  vocabulário para lista suspensa.

## Escopo fechado — o que entra

1. **Editor registrado na casca**: descritor `planilha` para `xlsx` e
   `csv` (extensão e MIME), implementando `DocumentEditor` (bytes entram,
   bytes saem; editor não toca disco). Abrir `.xlsx`/`.csv` pela linha de
   comando ou pela busca troca a tela para a grade; abrir Markdown volta
   ao editor de texto, sem mudar o comportamento dele.
2. **Grade TUI em tela cheia** (área principal): barra de fórmulas com
   endereço e conteúdo da célula, cabeçalho de colunas (A, B, ...),
   números de linha, cursor destacado, rolagem seguindo o cursor e barra
   de abas (XLSX). Exibição pt-BR agrupada por padrão (`1.655,35`),
   decisão da Lumen na DISC-002 — vem da crate, não é formatado aqui.
3. **Navegação**: setas, `PgUp`/`PgDn`, `Home`/`End` (início/fim da
   linha), `Tab`/`Shift+Tab` célula à direita/esquerda, `Alt+←`/`Alt+→`
   troca de aba (XLSX).
4. **Edição básica**: digitar ou `Enter`/`F2` abre edição da célula;
   `Enter` confirma e desce, `Tab` confirma e vai à direita, `Esc`
   cancela sem tocar o valor. Fórmula recalcula na confirmação (motor
   IronCalc via crate; funções em inglês com `;`, limitação conhecida do
   locale sem idioma pt). `Delete` limpa a célula.
5. **Desfazer/refazer**: `Ctrl+Z`/`Ctrl+Y` (XLSX pelo histórico da crate;
   CSV por pilha própria de edições).
6. **Salvar pela casca**: `Ctrl+S` salva direto e o autosave existente
   (debounce) vale também para a grade; regra de conflito por hash (#56)
   sem exceção — destino alterado por fora gera cópia de conflito e
   aviso, nunca sobrescreve às cegas.
7. **CSV com schema**: se existir `nome.schema.toml` ao lado, a casca o lê
   pelo storage e entrega ao editor. Confirmar valor fora do
   tipo/vocabulário/faixa é recusado com o erro localizado na barra de
   status e a edição continua aberta. Coluna de vocabulário: durante a
   edição, `↑`/`↓` cicla os valores permitidos (lista suspensa mínima).
   Salvar devolve CSV limpo (diff legível), como a crate já faz.

## Fora de escopo, explicitamente

Seleção retangular, clipboard entre aplicativos, colagem de bloco,
autofill, redimensionar coluna, congelar painéis, busca na grade,
impressão, formatação de célula, inserir/apagar linhas e colunas,
criar/renomear aba, prévia do gerador (pedigree), bloco `planilha`
embutido em Markdown, mouse, e fiação do storage Mocambo na interface
(o storage existe, #57; a grade nasce sobre o local, SPEC-002 seção 2).
Cada um desses é ticket próprio se virar necessidade — nada entra por
inércia. É a lista fechada que o ticket pede para não virar Sheets
caseiro infinito.

## Desenho

- Módulo novo `crates/mandu-tui/src/planilha.rs`: `PlanilhaEditor` com
  dois motores internos (XLSX via `joaju_planilhas::Planilha`, CSV via
  `TabelaCsv` + `Esquema` opcional), estado de grade (aba, cursor,
  rolagem, edição em curso) e renderização ratatui própria.
- `TuiApp` ganha `planilha: Option<PlanilhaEditor>`; quando presente, a
  grade é a tela e as teclas vão para ela (globais `Ctrl+Q`/`Ctrl+O`/
  `Ctrl+H` continuam valendo; `Ctrl+S` salva a grade em vez de abrir o
  Salvar Como do Markdown). Salvar/autosave/conflito reusam a sessão e a
  casca existentes; hooks de nota do Markdown não se aplicam a planilha.
- Dependência nova só no `mandu-tui`: `joaju-planilhas = "=0.1.0-dev.3"`
  do registry `lumen` (registro local da Gambi; alias em
  `.cargo/config.toml`, mesmo índice do registry `gambi` já usado).

## Critérios de aceite (testes)

- Abrir XLSX pela casca, navegar, editar célula, fórmula dependente
  recalcula, exibição agrupada pt-BR, desfazer/refazer, salvar e reabrir
  com valores e fórmulas preservados.
- Conflito: destino alterado por fora entre abrir e salvar gera cópia de
  conflito e preserva o destino.
- CSV: editar e salvar limpo; schema recusa valor fora do vocabulário e
  aceita o válido; `↑`/`↓` cicla o vocabulário durante a edição.
- Markdown continua abrindo, editando e salvando como antes (suíte
  existente verde), e arquivo sem editor registrado continua recusado.
