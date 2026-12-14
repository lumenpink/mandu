# Spec #64 — Contrato de referências v1 no Mandu

- **Ticket:** `#83` (implementar contrato de referências: modelo completo,
  extratos e picker em três passos).
- **Fonte:** `docs/contrato-referencias-bibliograficas.md` v1, aprovado
  pela Lumen em 2026-12-13 e mergeado no PR #82. Sem compatibilidade
  reversa com o formato atual (seção 10 do contrato).
- **Autorização:** expressa da Lumen em 2026-12-13 para resolver os
  tickets pendentes dos repos, com merge autorizado nesta frente.

## Escopo fechado — o que entra (core)

1. **Config:** `references.dir` vira lista de diretórios. O TOML aceita
   string única (legado de configuração) ou lista; internamente é
   `Vec<String>`. Padrão do contrato quando nada é configurado: `refs/`.
2. **Reconhecimento (contrato 3.2):** nota é referência com
   `type: reference` no frontmatter, ou com `citekey` **e** `zotero_key`
   onde estiver. Pasta sozinha não reconhece mais (quebra declarada na
   seção 10); `extract_reference_from_note*` (modelo enxuto `ReferenceMd`
   do picker atual) mantém o comportamento por caminho para as
   interfaces ainda não migradas, e o modelo novo mora em
   `parse_reference`.
3. **Modelo completo (contrato 4):** `Reference` com todos os campos da
   tabela 4.1, autores/editores/tradutores estruturados
   (`family`/`given`/`literal`), `citekeys_anteriores`, `zotero_version`,
   `attachments`, `zotero_orfa_desde`. Campo desconhecido do frontmatter
   é preservado: o modelo guarda o JSON bruto (`raw_frontmatter_json`),
   e a política de salvamento do core já preserva o frontmatter.
4. **Sem citekey = erro reportado:** referência reconhecida por
   `type: reference` sem `citekey` (ou sem `zotero_key`) gera
   `ReferenceDiagnostic::MissingCitekey/MissingZoteroKey`; **nenhuma
   chave é inventada** (contrato 1.3). Citekey duplicada (inclusive via
   alias de `citekeys_anteriores`) gera
   `ReferenceDiagnostic::DuplicateCitekey` com os dois caminhos — nunca
   "última vence" (contrato 3.3/1.7).
5. **Extratos (contrato 5):** `extract_excerpts(body)` lê os callouts
   `[!quote]`/`[!warning]` com âncora `^extrato-{chave}`: rótulo de
   página, índice físico (`page=` do link do Zotero), cor, texto,
   comentário separado, imagem embutida e marca de removido na origem.
   `ReferenceIndex` resolve citekey atual e alias, e resolve
   `(citekey, extrato)` para a citação.
6. **Sintaxe de citação (contrato 6):** módulo `citations`:
   `parse_citations` reconhece `[@k]`, `@k` narrativa (só citekey
   conhecida), `[-@k]`, múltiplas `[@a; @b]`, localizador livre,
   `[@k#^extrato-X]`, modo direto `![@k#^extrato-X]` e atributo
   `page=none|auto|N`. `resolve_page` aplica a precedência da seção
   6.3 (citação > `referencias.pagina: ocultar` do documento > padrão).
7. **Picker em três passos (contrato 8):** máquina de estado no core,
   `CitationPicker`: passo 1 busca por citekey/título/autor/ano com
   filtro inicial pelas coleções do documento (alternável); passo 2
   lista extratos (página + início do texto) + "sem extrato", com campo
   de página pré-preenchido e removível; passo 3 escolhe modo
   (simples / referência do extrato / direta) e forma (parentética /
   narrativa). `build_syntax()` devolve exatamente a sintaxe da seção 6.
   A TUI usa a máquina (teclas da tabela da seção 8); as demais
   interfaces consomem a mesma máquina quando migrarem o modal.
8. **Migração (contrato 10):** `migrate_bare_citations(texto, índice)`
   converte `@citekey` solta conhecida para `[@citekey]`, fora de
   blocos de código, sem tocar em e-mail nem em citação já entre
   colchetes, e devolve relatório (linha, citekey) do que mudou.

## Fora de escopo

- tatupeba e Joaju (repos próprios; o contrato é a fronteira).
- Regeneração da base Obsidian legada (é do tatupeba).
- Modais de GUI/mobile/web: consomem `CitationPicker` do core numa
  migração própria; neste ticket a interface ligada é a TUI.
- Renderização ABNT/Vancouver (é do Joaju, a partir destes MDs).

## Aceite

- Testes novos do core cobrem config-lista, reconhecimento, modelo,
  diagnósticos, extratos, sintaxe, precedência de página, picker e
  migração (vermelhos antes da implementação).
- Suíte existente verde, salvo os testes de config atualizados para o
  novo tipo de `references.dir` (quebra declarada do contrato).
- fmt e clippy limpos nos crates tocados.
