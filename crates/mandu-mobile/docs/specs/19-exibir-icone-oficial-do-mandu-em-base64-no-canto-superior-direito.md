# Especificação 19: Exibir Ícone Oficial do Mandu em Base64 no Canto Superior Direito

- **ID do Ticket:** #19
- **Status:** Concluído (DD-TDD Fase 9)
- **Autora:** Lumen
- **Alinhamento:** GOST 3.0.0 (Rust)

## 1. Contexto & Motivação
No cliente móvel do Mandu (`mandu-mobile`), a tag de imagem do ícone da marca estava posicionada no bloco esquerdo do cabeçalho, com o caminho relativo `src: "icon.png"`.

No ambiente Android (Dioxus Mobile / Android WebView), referências relativas de imagem locais não são resolvidas pelo carregador padrão de assets da WebView, fazendo com que o ícone ficasse invisível. Além disso, a identidade visual do app deve posicionar o ícone oficial no **canto superior direito** da barra de aplicativo (`header`), ao lado das opções de visualização.

## 2. Requisitos Técnicos
1. **Embutimento de Asset (Data URI Base64):**
   - Embutir o arquivo `assets/icon.png` em uma constante `MANDU_ICON_DATA_URI` no formato `data:image/png;base64,...`.
   - Garantir renderização imediata, síncrona e hermética no WebView sem requisições HTTP locais ou falhas de caminho de arquivo.

2. **Posicionamento no Canto Superior Direito:**
   - Remover a tag `img` quebrada do contêiner esquerdo (onde ficam `☰ Cofre` e o título da nota).
   - Inserir a imagem no contêiner direito do cabeçalho (`header`), à direita dos botões de alternância de modo (`Editar`, `Dividida`, `Visualizar`).
   - Dimensões: 28x28 pixels com `border-radius: 6px`, `object-fit: contain` e `flex-shrink: 0`.

3. **Critérios de Aceitação:**
   - Teste unitário verificando que `src/app.rs` embute `data:image/png;base64,` e posiciona o ícone no bloco direito do cabeçalho.
   - `cargo test`, `cargo fmt --check` e `cargo clippy --all-targets -- -D warnings` sem advertências.
