# Contrato de referências bibliográficas — Mandu, tatupeba/Zotero e Joaju

- **Versão do contrato:** 1 (proposta para revisão)
- **Data:** 2026-12-13
- **Estado:** em desenvolvimento. Este documento busca o melhor desenho,
  sem compromisso de compatibilidade reversa com o formato atual das notas
  ou do código. Onde o contrato quebra o formato existente, a quebra é
  declarada na seção 10, com caminho de migração ou regeneração.
- **Requisito que permanece:** a nota de referência é Markdown comum, abre
  e edita bem no Obsidian, e sobrevive à ida e volta entre Obsidian e Mandu
  sem perda silenciosa.

## 1. Princípios

1. **Uma referência = um arquivo Markdown.** Não existe `.bib` no contrato.
   BibTeX está abandonado como formato: se o Better BibTeX exportar algo
   internamente para o tatupeba, é transporte interno dele, nunca artefato
   que Mandu ou Joaju leiam.
2. **Tudo no frontmatter.** Todos os campos bibliográficos da referência
   moram no frontmatter (FM) da nota. O corpo guarda resumo, extratos e
   anotações da pessoa, nunca metadado que só exista no corpo.
3. **A citekey é do Better BibTeX.** A chave de citação é sempre a que o
   plugin Better BibTeX do Zotero atribui ao item. Mandu e tatupeba nunca
   inventam citekey. Item sem citekey do Better BibTeX é erro de
   sincronização a reportar, não oportunidade de gerar chave própria.
4. **Identidade é a chave do Zotero, citação é a citekey.** O vínculo
   estável com o Zotero é a chave interna do item (`zotero_key`). A
   citekey pode mudar no Zotero; o contrato trata isso sem quebrar
   documentos que já citam (seção 3.3).
5. **Extrato é cidadão de primeira classe.** Texto selecionado no Zotero
   vira extrato ancorado na nota de referência, citável de duas formas:
   citação direta com o texto completo, ou só a referência com página
   (seção 6).
6. **Página é dado, não texto livre.** Página vem do extrato ou da citação
   de forma estruturada, pode ser removida ou substituída por valor
   arbitrário, e pode ser desligada para o documento inteiro com override
   local (seção 6.3).
7. **Falha é barulhenta.** Citekey duplicada, citação não resolvida,
   extrato sumido e campo inválido geram diagnóstico visível. Nada some
   em silêncio.
8. **Frontmatter sempre, `modified`, LF.** Nota de referência segue o
   regime geral do Mandu: frontmatter presente, campo `modified` (não
   `modificado`), quebras de linha Unix.

## 2. Quem faz o quê

| Peça | Responsabilidade |
|---|---|
| **Zotero + Better BibTeX** | Fonte da verdade bibliográfica e das anotações. Dono da citekey. |
| **tatupeba** | Gera e atualiza as notas de referência a partir do Zotero, respeitando as zonas geradas e preservando o resto (seção 7). Nunca gera `.bib`. |
| **Mandu** | Indexa as referências, oferece o citation picker com escolha de página/extrato e modo de inserção (seção 8), edita notas sem destruir campo desconhecido. |
| **Joaju** | Renderiza citação e bibliografia **só a partir dos MDs**, no HTML e no PDF pelo mesmo resolvedor, nos perfis ABNT, Vancouver e demais. Sem `.bib`, sem CSL embutido de exemplo. |
| **Obsidian** | Editor alternativo da mesma base. A nota e a sintaxe de citação precisam continuar legíveis nele. |

## 3. Arquivo da referência

### 3.1 Nome e localização

- Arquivo: `{citekey}.md`, direto no diretório de referências do cofre.
- O diretório é configurável (`references.dir` no Mandu, equivalente no
  tatupeba e no Joaju). Sem configuração, o padrão é `refs/`. A
  configuração aceita **lista** de diretórios, porque uma base real pode
  ter referências em mais de um lugar.
- Subpastas dentro do diretório de referências são livres e não mudam a
  identidade da referência.

### 3.2 Reconhecimento

Uma nota é referência quando tem `type: reference` no frontmatter.
Como rede de segurança na indexação que já varre o cofre, nota com
`citekey` **e** `zotero_key` no frontmatter também é reconhecida, esteja
onde estiver. Pasta sozinha não torna nota referência: é o frontmatter
que manda, não o endereço.

### 3.3 Mudança de citekey

Se a citekey mudar no Zotero, o tatupeba, ao sincronizar:

1. localiza a nota pela `zotero_key` (não pelo nome do arquivo);
2. renomeia o arquivo para a nova citekey;
3. registra a citekey antiga em `citekeys_anteriores` no frontmatter.

Joaju e Mandu resolvem citekey antiga pelo alias, emitindo aviso de
citação desatualizada, e o Mandu oferece atualizar os documentos que a
usam. Citekey duplicada entre duas notas é erro de indexação reportado,
nunca "última vence".

## 4. Frontmatter da referência

### 4.1 Campos

Todos os campos que o Zotero/Better BibTeX conhece aparecem no FM.
Campo vazio é omitido, nunca emitido em branco.

| Campo | Obrigatório | Tipo | Origem no Zotero |
|---|---|---|---|
| `type` | sim | sempre `reference` | contrato |
| `referencia_contrato` | sim | inteiro, versão deste contrato | contrato |
| `citekey` | sim | string, chave do Better BibTeX | Better BibTeX |
| `citekeys_anteriores` | não | lista de strings | tatupeba, ao renomear |
| `zotero_key` | sim | string, chave interna do item | Zotero |
| `zotero_version` | sim | inteiro, versão do item na última sincronização | Zotero |
| `title` | sim | string | `title` |
| `subtitle` | não | string | parte do título, quando separável |
| `authors` | sim* | lista estruturada (4.2) | `creators` com papel de autor |
| `editors` | não | lista estruturada | `creators` com papel de editor/organizador |
| `translators` | não | lista estruturada | `creators` com papel de tradutor |
| `year` | sim* | inteiro | ano de `date` |
| `date` | não | string ISO ou como no Zotero | `date` |
| `item_type` | sim | string (`book`, `journalArticle`, `thesis`, …) | `itemType` |
| `container_title` | não | string | `publicationTitle` / `bookTitle` / `proceedingsTitle` |
| `publisher` | não | string | `publisher` |
| `place` | não | string | `place` |
| `edition` | não | string | `edition` |
| `volume` | não | string | `volume` |
| `issue` | não | string | `issue` / `number` |
| `pages` | não | string, intervalo da obra | `pages` |
| `doi` | não | string | `DOI` |
| `isbn` | não | string | `ISBN` |
| `issn` | não | string | `ISSN` |
| `url` | não | string | `url` |
| `accessed` | não | data ISO | `accessDate` |
| `language` | não | string | `language` |
| `abstract` | não | string | `abstractNote` |
| `collections` | não | lista de caminhos `Pai/Filho` | coleções do Zotero |
| `tags` | não | lista de strings | tags do Zotero + `referencia_zotero` |
| `attachments` | não | lista de `{zotero_key, filename, content_type}` | anexos do item |
| `modified` | sim | timestamp RFC 3339 | última escrita da nota |
| `zotero_extra` | não | mapa | qualquer campo do item sem campo próprio acima |

\* `authors` e `year` podem faltar numa obra genuinamente sem autor ou
sem data; nesse caso o campo é omitido e a renderização usa a regra do
perfil (ex. `ANÔNIMO`, `s.d.` no ABNT), nunca um valor inventado no FM.

### 4.2 Autores estruturados

Autor é dado estruturado, não string solta nem wikilink, porque ABNT e
Vancouver precisam de sobrenome e nome separados:

```yaml
authors:
  - family: Silva
    given: João Pedro
  - family: Santos
    given: Maria
  - literal: Organização Mundial da Saúde
```

- `family` + `given` para pessoa; `literal` para autor institucional ou
  nome que não se decompõe.
- Papéis separados em `authors`, `editors`, `translators`. Editor não
  entra como autor.
- O vínculo com nota de autor no cofre, se desejado, é campo derivado
  opcional `author_links` com wikilinks, gerado pelo tatupeba, nunca a
  fonte do dado.

### 4.3 Campo desconhecido e edição manual

- Campo do frontmatter que o contrato não conhece é **preservado** por
  tatupeba, Mandu e Joaju, na ida e volta, sem reordenação destrutiva.
- Campo do item do Zotero sem campo próprio no contrato vai para
  `zotero_extra`, para nenhuma chave se perder.
- Os campos da tabela 4.1 são de propriedade do tatupeba: ele os
  atualiza na sincronização. Qualquer outro campo é da pessoa e nunca é
  tocado.

## 5. Extratos no corpo da nota

Texto selecionado no Zotero (grifo, sublinhado, anotação de texto,
imagem, desenho) vira um extrato na seção de extratos do corpo, dentro
da zona gerada (seção 7). Cada extrato tem âncora estável derivada da
chave da anotação no Zotero:

```markdown
> [!quote]+ Extrato · p. 42 · [abrir no PDF](zotero://open-pdf/library/items/ABCD1234?page=43)
> O texto selecionado, exatamente como está no documento,
> com todas as linhas dentro do callout.
>
> Comentário da pessoa sobre o extrato, quando houver.
^extrato-EFGH5678
```

Regras do formato:

- **Âncora:** `^extrato-{chave-da-anotação-no-Zotero}`, como block-id do
  Obsidian ao fim do bloco. É o identificador que a citação referencia
  (seção 6). Não muda se o texto for reextraído.
- **Página:** o cabeçalho mostra o rótulo de página como aparece no
  documento (`p. 42`, `p. xii`, `p. 42-43`). O link para o PDF usa o
  índice físico da página, que pode diferir do rótulo. Os dois valores
  são dados do extrato e o tatupeba os mantém; a página que a citação
  renderiza é o rótulo.
- **Texto:** fiel à seleção, multilinha dentro do callout, sem
  reescrita. Sublinhado e grifo têm o mesmo formato; a cor da anotação,
  quando existir, é registrada no cabeçalho (`· cor: amarelo`) para quem
  usa cor como código, sem afetar a citação.
- **Comentário:** o comentário da anotação no Zotero entra no mesmo
  bloco, separado do texto citado, para nunca ser confundido com a voz
  do autor citado.
- **Imagem e desenho:** extrato visual embute o arquivo gerado
  (`![[attachments/{chave}.png]]`) dentro do mesmo formato de bloco,
  com a mesma âncora.
- **Ordem:** por posição no documento (página, depois posição na
  página), estável entre sincronizações.

### 5.1 Extrato que muda ou some no Zotero

- Texto ou comentário alterado no Zotero: o tatupeba atualiza o bloco,
  mantendo a âncora. Documento que cita o extrato no modo direto
  (6.2) passa a mostrar o texto novo na próxima renderização; o Mandu
  avisa quando um extrato citado mudou desde a última sincronização.
- Extrato apagado no Zotero: o tatupeba **não apaga** o bloco. Ele o
  marca como removido na origem, mantendo texto e âncora:

  ```markdown
  > [!warning]+ Extrato removido no Zotero em 2026-12-13 · p. 42
  > O texto que estava selecionado.
  ^extrato-EFGH5678
  ```

  Documento que cita continua resolvendo, com aviso. Apagar de vez é
  decisão manual da pessoa, na nota.

## 6. Sintaxe de citação no documento que cita

A sintaxe é a do Pandoc onde ela já resolve, estendida só onde o
contrato precisa de extrato e controle de página. No Obsidian, a
citação aparece como texto legível e o link de extrato segue a
convenção de block-id que ele já entende.

### 6.1 Citação simples

```markdown
[@silva2024]              → (SILVA, 2024)
@silva2024                → Silva (2024)          (narrativa)
[@silva2024, p. 42]       → (SILVA, 2024, p. 42)
[@silva2024; @santos2023] → (SILVA, 2024; SANTOS, 2023)
[-@silva2024]             → (2024)                (suprime autor)
```

- Citekey é reconhecida pelo conjunto de caracteres que o Better
  BibTeX gera; `@` seguido de citekey inexistente em contexto de
  citação gera diagnóstico, não silêncio. E-mail e menção comum não são
  citação: a forma narrativa só vale para citekey que existe no índice.
- Localizador livre continua aceito (`cap. 3`, `pp. 42-45`), mas página
  de extrato segue a regra estruturada da seção 6.3.

### 6.2 Citar um extrato: os dois modos

```markdown
[@silva2024#^extrato-EFGH5678]
```

**Modo referência** (só a referência, com a página do extrato):
renderiza `(SILVA, 2024, p. 42)`, com link para o extrato na nota de
referência. A página vem do extrato, ninguém digita número à mão.

```markdown
![@silva2024#^extrato-EFGH5678]
```

**Modo direto** (citação direta automática): o Joaju expande o texto
completo do extrato como citação, curta entre aspas ou longa em bloco
recuado conforme o perfil e o tamanho, seguida da referência com
página. O texto não é copiado para o documento que cita: ele vive só
na nota de referência e é expandido na renderização, então correção
do extrato na origem se propaga.

### 6.3 Página: remover, substituir, desligar no documento

Toda citação aceita o atributo `page`, com três valores:

```markdown
[@silva2024#^extrato-EFGH5678, page=137]   página arbitrária (numeração do Zotero errada)
[@silva2024#^extrato-EFGH5678, page=none]  sem página nesta citação
[@silva2024#^extrato-EFGH5678, page=auto]  página do extrato, mesmo se o documento desligou
[@silva2024, page=none]                    idem, citação simples
```

O documento inteiro pode desligar páginas no frontmatter dele, para
publicação que exige citação sem página:

```yaml
referencias:
  pagina: ocultar
```

Precedência, da mais forte para a mais fraca:

1. `page=` na citação (`137`, `none` ou `auto`) — sempre vence;
2. `referencias.pagina: ocultar` no frontmatter do documento;
3. padrão: mostrar a página (do extrato, ou do localizador escrito).

Ou seja: documento sem páginas continua podendo reativar a página numa
citação específica com `page=auto` ou `page=137`, e documento com
páginas pode remover numa citação específica com `page=none`.

### 6.4 Bibliografia

- A lista de referências contém as obras citadas e resolvidas, sem
  duplicar, formatada pelo perfil do documento (`perfil` /
  `referencias.estilo`), a partir dos frontmatters das notas.
- Ano-letra (`2024a`, `2024b`) é calculado na renderização quando duas
  obras citadas colidem em autor e ano; nunca é gravado na nota.
- Citação não resolvida aparece marcada no documento renderizado e
  listada nos diagnósticos da renderização. Nunca some em silêncio.
- HTML e PDF usam o mesmo resolvedor e os mesmos dados. Não há caminho
  de renderização com `.bib`.

## 7. Zonas geradas e edição manual

O corpo da nota de referência tem zonas geradas marcadas, e tudo fora
delas é da pessoa:

```markdown
# Título da obra

<!-- gerado:tatupeba:inicio id=resumo -->
## Resumo
…
<!-- gerado:tatupeba:fim id=resumo -->

<!-- gerado:tatupeba:inicio id=extratos -->
## Extratos
…
<!-- gerado:tatupeba:fim id=extratos -->

## Minhas notas

Texto livre da pessoa. O tatupeba nunca toca aqui.
```

- O tatupeba reescreve só dentro das zonas marcadas e os campos de
  propriedade dele no frontmatter. Fora disso, preserva byte a byte.
- Nota sem marcadores (legada ou escrita à mão) não é sobrescrita: o
  tatupeba adota a nota inserindo as zonas sem apagar o conteúdo
  existente, ou reporta e pula, conforme configuração. Sobrescrita
  total silenciosa está proibida pelo contrato.
- Referência que some do Zotero não apaga a nota: ela é marcada como
  órfã no frontmatter (`zotero_orfa_desde`) e reportada. Apagar é
  decisão manual.

## 8. Atalhos de inserção no Mandu

O citation picker é um fluxo de três passos, igual em todas as
interfaces, com o mesmo vocabulário:

1. **Escolher a referência** — busca por citekey, título, autor e ano;
   filtro inicial pelas coleções declaradas no documento, alternável.
2. **Escolher página ou extrato** — lista os extratos da referência
   (página + começo do texto) e a opção "sem extrato"; campo de página
   editável, pré-preenchido com a página do extrato escolhido, com
   ação de remover a página.
3. **Escolher o modo** — referência simples, só referência do extrato,
   ou citação direta completa; e a forma narrativa ou parentética
   quando aplicável.

Atalhos na TUI (equivalentes nas outras interfaces):

| Tecla | Ação |
|---|---|
| `Ctrl+R` | abre o picker no passo 1 |
| `Enter` | avança / confirma inserindo no modo referência |
| `Shift+Enter` | confirma inserindo no modo direto (extrato) |
| `Tab` | alterna coleções do documento / todas; no passo 2, vai ao campo de página |
| `Ctrl+P` | remove/restaura a página da citação sendo montada |
| `Esc` | volta um passo; no passo 1, cancela |

A inserção é sempre na posição do cursor, em qualquer interface, e
dispara o salvamento normal da nota. O texto inserido é exatamente a
sintaxe da seção 6, legível e editável à mão depois.

## 9. Exemplo completo

Nota de referência gerada:

```markdown
---
type: reference
referencia_contrato: 1
citekey: silvaEducacaoPopular2024
zotero_key: ABCD1234
zotero_version: 42
title: Educação popular e território
authors:
  - family: Silva
    given: João Pedro
year: 2024
item_type: book
publisher: Editora Exemplo
place: Florianópolis
isbn: 978-85-000-0000-0
collections:
  - Pesquisa/Educação
tags:
  - referencia_zotero
modified: 2026-12-13T16:00:00Z
---

# Educação popular e território

<!-- gerado:tatupeba:inicio id=resumo -->
## Resumo
…
<!-- gerado:tatupeba:fim id=resumo -->

<!-- gerado:tatupeba:inicio id=extratos -->
## Extratos

> [!quote]+ Extrato · p. 42 · [abrir no PDF](zotero://open-pdf/library/items/WXYZ9876?page=43)
> O território não é cenário da prática educativa, é parte dela.
>
> Ligar com o capítulo 2 da dissertação.
^extrato-EFGH5678
<!-- gerado:tatupeba:fim id=extratos -->

## Minhas notas
```

Documento citando, nos dois modos e com os controles de página:

```markdown
---
title: Capítulo 2
referencias:
  pagina: ocultar
---

A relação entre território e prática já foi formulada de forma direta:

![@silvaEducacaoPopular2024#^extrato-EFGH5678, page=auto]

A mesma passagem sustenta o argumento do capítulo anterior
[@silvaEducacaoPopular2024#^extrato-EFGH5678], e a obra como um todo
dialoga com o debate mais amplo [@silvaEducacaoPopular2024].

Quando a numeração do PDF diverge da edição impressa, a página é
corrigida na citação [@silvaEducacaoPopular2024#^extrato-EFGH5678, page=137].
```

Nesse documento, as páginas estão desligadas pelo frontmatter; a
citação direta reativa com `page=auto`, a do capítulo anterior sai sem
página, e a última mostra a página arbitrária 137 porque valor
explícito sempre vence.

## 10. Estado atual, quebras e migração

Levantamento de 2026-12-13, resumido. O contrato não preserva estes
formatos; referências são geradas, então regenerar é o caminho.

| Peça | Hoje | Quebra / migração |
|---|---|---|
| tatupeba | Lê API Web do Zotero; citekey do `extra` do Better BibTeX ou gerada por ele; emite FM parcial com autores wikilink; extrato sem âncora, sem cor, comentário solto; sobrescreve a nota inteira; gera `referencias.bib` | Passa a exigir citekey do Better BibTeX; emite FM completo da seção 4 com autores estruturados; extrato ancorado; zonas geradas; para de gerar `.bib`. Notas existentes são regeneradas; 15 notas legadas com chave interna de 8 caracteres são renomeadas para a citekey do Better BibTeX, com alias registrado |
| Mandu | Reconhece referência por pasta/`tipo: referencia`; modelo enxuto sem extrato; picker insere `@citekey` nu, busca só citekey/título; `references.dir` único; salvamento inconsistente entre interfaces | Reconhecimento por `type: reference`/`citekey`+`zotero_key`; modelo completo com extratos; picker em três passos inserindo a sintaxe da seção 6; `references.dir` vira lista; política de salvamento única no core |
| Joaju | Resolve `[@k]`, `@k`, `[[k\|p.]]` só no HTML, com modelo de 7 campos; PDF usa `.bib`/CSL de exemplo embutido; Vancouver é numeração sobre entrada ABNT; sem extrato, ano-letra, narrativa ou diagnóstico | Resolvedor único HTML+PDF a partir dos MDs; modelo completo; sintaxe da seção 6 com extrato e controle de página; ABNT e Vancouver de verdade; diagnósticos explícitos. O `.bib` de exemplo e o caminho Typst com bibliografia embutida são removidos |
| Base Obsidian | 34 referências com FM mínimo, autores wikilink, extratos em callout sem âncora; notas de autor consultam `authors` via Dataview | Regeneração pelo tatupeba no formato novo; consulta das notas de autor passa a usar `author_links` ou o campo estruturado; citações `@citekey` existentes nos documentos são migradas para `[@citekey]` por ferramenta de migração do Mandu, com relatório |

## 11. Decisões pendentes da Lumen

O contrato está escrito com recomendação em cada item; nenhum deles
trava a revisão do documento.

1. **Sintaxe do modo direto.** Recomendação: `![@citekey#^extrato-…]`,
   por analogia com embed do Obsidian. Alternativa: atributo
   `[@citekey#^extrato-…, modo=direto]`, mais explícito e mais verboso.
2. **Idioma dos campos do FM.** Recomendação: inglês (`type`, `title`,
   `authors`), que é o que Zotero, CSL e o restante do ecossistema já
   falam, com `referencia_contrato` como única exceção nomeada.
   Alternativa: português integral.
3. **`author_links` derivado.** Manter wikilinks de autor gerados para
   as notas de autor e Dataview, ou aposentar nota de autor e deixar o
   índice do Mandu responder quem escreveu o quê. Recomendação: manter
   derivado, custo baixo e preserva o jardim atual.
4. **Cor do extrato como código.** Registrar a cor no cabeçalho já está
   no contrato; falta decidir se cor ganha significado no ecossistema
   (ex. amarelo = citar, verde = discordar) e filtro no picker.
   Recomendação: registrar agora, significar depois, com o uso real.
5. **`apud` e citação de citação.** Fora da versão 1. Recomendação:
   entrar só quando um documento real precisar, com sintaxe Pandoc
   estendida, em vez de desenhar no vazio.
6. **Onde mora este contrato.** Recomendação: este documento no repo do
   Mandu como fonte, com tickets nos três repos apontando para ele; se
   um dia houver repo de especificações da Tulipa, ele migra inteiro.
