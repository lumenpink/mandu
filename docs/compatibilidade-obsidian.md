# Compatibilidade Obsidian + joaju-obsidian (mandu#71)

Inventário verificável do que o Mandu lê e escreve hoje, com teste de ida e
volta automatizado em
`crates/mandu-core/tests/obsidian_compat_roundtrip_test.rs` (14 testes).

**Limite deste inventário:** a base de conhecimento real não estava acessível
nesta análise (arquivos ainda não migrados para o Mocambo; vault atual é
local). Nada aqui descreve a base real — descreve o código do Mandu, o
plugin `joaju-obsidian`, o gerador `tatupeba` e a SPEC. A seção final lista
o que só a base real responde.

## Critério operacional de "100% compatível"

1. Nota escrita no Obsidian (+ joaju-obsidian), aberta e salva no Mandu,
   volta **byte a byte igual**, exceto diffs listados e justificados neste
   documento. Hoje os únicos diffs aceitos são: atualização de `modified:`
   quando a chave já existe, e newline final POSIX.
2. Nota escrita no Mandu abre no Obsidian sem sintaxe estranha: nada que só
   o Mandu entenda pode ser gravado no arquivo sem equivalente no Obsidian.
3. Recurso que o Mandu não interpreta (Dataview, Templater, bloco
   desconhecido) atravessa o save **intacto**, nunca reescrito nem apagado.
4. O formato da base não vira refém do Mandu: sair do Mandu de volta para o
   Obsidian é sempre possível sem conversão.

Estado atual contra o critério: o item 3 passa; os itens 1 e 2 têm os gaps
nomeados abaixo, cada um com teste de caracterização marcado `gap_*`.

## Caminhos de salvamento (divergência interna)

| Interface | Ao salvar |
| :--- | :--- |
| TUI, GUI, server | `Linter::apply_save_hooks`: CRLF→LF, injeta/atualiza `modified:`, cria frontmatter se não houver, newline final |
| Mobile | Salva cru, só garante newline final |
| Casca de storage (`shell.rs`) | Escreve os bytes recebidos, sem hook |

A mesma nota editada no mobile e na TUI produz diffs diferentes. Unificar a
política de salvamento é pré-requisito do critério 1.

## Inventário

| Recurso | Sintaxe | Mandu lê | Escreve sem perda | Evidência | Gap |
| :--- | :--- | :---: | :---: | :--- | :--- |
| Frontmatter YAML | `---` … `---` | sim | sim, se `modified` já existe | `nota_obsidian_completa_volta_byte_a_byte` | sem frontmatter, ganha um ao salvar (TUI/GUI/server) |
| Propriedades Obsidian | `aliases`, `tags`, `cssclasses` | parcial: `tags` sim, `aliases`/`cssclasses` ignorados | sim, preservados no arquivo | `aliases_ficam_no_frontmatter_mas_nao_sao_lidos` | resolução de link não usa `aliases` |
| Chaves em português | `titulo`, `modificado`, `autores`, `ano`, `tipo` | sim | não: `modificado` vira `modified` ao salvar | `gap_modificado_eh_renomeado_para_modified` | renomeação silenciosa |
| Wikilink | `[[nota]]`, `[[pasta/nota]]` | sim | sim | `wikilinks_alias_e_pasta_sao_extraidos` | — |
| Wikilink com apelido | `[[nota\|apelido]]` | sim | sim | idem | — |
| Wikilink para heading/bloco | `[[nota#Seção]]`, `[[nota#^abc]]` | parcial: fragmento vira parte do alvo | sim | `gap_wikilink_heading_bloco_e_embed_nao_sao_decompostos` | backlink/resolução tratam fragmento como nome |
| Embed | `![[imagem.png]]`, `![[nota]]` | parcial: vira link comum | sim | idem | embed não distinguido de link |
| Tags inline | `#tag`, `#pai/filha` no corpo | não, só frontmatter | sim | `gap_tags_inline_nao_sao_indexadas` | índice de tags incompleto |
| Callout | `> [!note]`, `> [!abstract]` | sim (pipeline Joaju) | sim | nota completa + tatupeba | — |
| Highlight / comentário / math / footnote / block id | `==x==`, `%%x%%`, `$x$`, `[^1]`, `^abc` | sim (pipeline Joaju) | sim | nota completa | — |
| Blocos joaju-obsidian | `pedtools`, `kinship2`, `d2`, `plantuml`, `graphviz`, `openchemlib`, `openbabel`, `table` | parcial: só `d2`, `graphviz`, `table` batem | sim, intactos | `gap_nomes_de_bloco_joaju_obsidian_nao_batem_com_mandu` | nomes divergem dos do Mandu |
| Blocos só do Mandu | `pedigree`, `chem`, `lirica`, `wireframe`, `sequence`, `graph`, `typst`, `unfurl`, `svg`, `mermaid` | sim | sim | idem | não renderizam no Obsidian (critério 2) |
| Fonte externa em bloco | `%% src=...` / `%% file=...` (joaju-obsidian) | não verificado no Mandu | sim, intacto | leitura de `joaju-obsidian/main.js` | confirmar suporte |
| Cards de link | link isolado, `[!title](url)` | sim (`unfurl`, pipeline) | sim | SPEC §5 | — |
| Frontmatter do Fuxico | `fuxico_pdf`, `fuxico_md`, tag `fuxico` | ignorado | preservado | leitura de `joaju-obsidian/main.js` | — |
| Referência tatupeba | frontmatter `title/authors[[wikilink]]/year/citekey/doi/collections/tags`, callout `[!abstract]`, `zotero://` | sim, se em `refs/` ou com `tipo/type` | sim, só ganha `modified:` | `referencia_tatupeba_eh_lida_e_sobrevive_ao_save` | fora de `refs/` não é reconhecida |
| Dataview / Templater | ` ```dataview `, `<% tp... %>` | não | sim, intactos | `blocos_joaju_e_dataview_e_templater_sobrevivem_ao_save` | sem equivalente (SPEC fases 2–3) |
| Canvas / Slides / Graph | `.canvas`, apresentações | não | n/a | SPEC §5: eliminado | decisão registrada, não gap |
| Templates | nota diária/única com template textual | sim, cópia literal | sim | `vault.rs` (`create_daily_note`, `create_unique_note`) | sem variáveis (Templater é fase 2) |
| CRLF (Windows) | `\r\n` | sim | não: vira LF | `gap_crlf_vira_lf_ao_salvar` | diff em toda nota tocada |
| Frontmatter com linhas em branco antes | `\n---` | sim (leitura) | não: duplica o bloco | `gap_linhas_em_branco_antes_do_frontmatter_duplicam_o_bloco` | leitura e escrita discordam |
| Separador temático inicial | `---` … `---` sem YAML | n/a | não: injeta `modified:` no texto | `gap_separador_tematico_no_inicio_vira_frontmatter` | parser de frontmatter é textual, não YAML |

## SPEC §5 × código

A matriz de migração de plugins da SPEC promete "Core (MVP)" para itens que
o código entrega parcialmente: links inversos existem, mas com fragmento
`#heading` grudado no alvo; painel de etiquetas só enxerga tag de
frontmatter; o linter de `modified` é justamente a maior fonte de reescrita
agressiva. Canvas/Slides/Graph e Metadata Menu constam como eliminados por
decisão — compatibilidade de formato não exige reimplementá-los, exige não
destruir os arquivos, o que o save atual cumpre.

## Gaps ordenados por risco para a migração

1. **Nomes de bloco divergentes** (`pedtools` × `pedigree`, `openchemlib` ×
   `chem` etc.): nota da base escrita no Obsidian não renderiza o bloco no
   Mandu e vice-versa. É o gap que quebra o uso diário nos dois sentidos.
   Correção provável: aceitar os nomes canônicos do joaju-obsidian como
   aliases no Mandu, sem renomear o que já existe nas notas.
2. **Injeção de frontmatter ao salvar** (TUI/GUI/server, não no mobile):
   toda nota sem frontmatter ganha um; diff em massa na base e conflito com
   a regra "mais recente manda" do Mocambo. Decisão necessária: `modified`
   só onde já existe, ou política explícita e igual em todas as interfaces.
3. **Parser textual de frontmatter**: linhas em branco antes do `---`
   duplicam o bloco; separador temático vira frontmatter. Risco de
   corrupção silenciosa em nota fora do padrão.
4. **`aliases` não lidos**: resolução de link e backlinks ignoram o recurso
   central do Obsidian para nomes alternativos.
5. **Fragmento e embed não decompostos** em wikilinks: backlinks e
   navegação erram em `[[nota#heading]]` e `![[embed]]`.
6. **Tags inline não indexadas**: busca e painel de etiquetas incompletos
   em relação ao Obsidian.
7. **Referência tatupeba depende do caminho** `refs/`: reorganizar a base
   faz referências sumirem do índice. O tatupeba poderia emitir
   `type: reference`, ou o Mandu reconhecer `citekey` como sinal suficiente.
8. **Renomeação `modificado` → `modified` e CRLF → LF**: diffs pequenos,
   mas em toda nota tocada; importam para quem alterna entre os dois apps.

Cada gap tem teste `gap_*` correspondente; corrigir um gap significa
inverter o teste dele, não apagá-lo.

## O que só a base real responde (perguntas para a Lumen)

1. Quais plugins do Obsidian estão ativos de fato hoje, além do
   joaju-obsidian? A matriz da SPEC §5 é de uma auditoria anterior; ela
   ainda reflete o vault atual?
2. A base usa Dataview/Templater de verdade, ou só constam na matriz?
3. Quais nomes de bloco aparecem nas notas reais: os do joaju-obsidian
   (`pedtools`, `openchemlib`…), os do Mandu (`pedigree`, `chem`…), ou os
   dois misturados?
4. Que fração das notas não tem frontmatter, e que fração usa `aliases`,
   tags inline e wikilink com `#heading`/`#^bloco`? Isso dimensiona os
   gaps 2, 4, 5 e 6.
5. As referências do tatupeba vivem todas em `refs/`? Com `@` no nome do
   arquivo ou sem?
6. Há notas com CRLF (editadas no Windows) e notas começando com separador
   temático ou linhas em branco antes do frontmatter?
7. Quando o Mocambo tiver a base, rodar este mesmo ida e volta sobre uma
   amostra real e substituir os fixtures sintéticos por ela.
