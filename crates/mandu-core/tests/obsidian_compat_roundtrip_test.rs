//! Ida e volta Obsidian + joaju-obsidian (mandu#71).
//!
//! Critério: nota escrita no Obsidian, salva pelo caminho real do Mandu
//! (`Linter::apply_save_hooks`, usado por TUI/GUI/server; o mobile salva
//! cru, só garantindo newline final), volta byte a byte igual — exceto
//! diffs explicitamente listados aqui e em
//! `docs/compatibilidade-obsidian.md`.
//!
//! Testes marcados GAP são de caracterização: documentam o comportamento
//! atual que quebra o critério, para o gap não passar despercebido.
//! Quando o gap for corrigido, o teste correspondente deve ser invertido.

use mandu_core::linter::Linter;
use mandu_core::preview::{PreviewEngine, PreviewSegment};
use mandu_core::refs::{extract_reference_from_note, extract_wikilinks};
use mandu_core::vault::Vault;
use std::path::Path;

const TS: &str = "2026-12-13T12:00:00Z";

fn save(content: &str) -> String {
    Linter::apply_save_hooks(content, TS)
}

#[test]
fn nota_obsidian_completa_volta_byte_a_byte() {
    // Frontmatter típico do Obsidian (aliases, tags, cssclasses) + corpo
    // com callout, highlight, comentário %%, math, footnote, block id,
    // tag inline e wikilinks. Com `modified` já no timestamp do save,
    // nada pode mudar.
    let nota = "---\ntitle: Nota de teste\naliases:\n  - Apelido\ntags:\n  - pesquisa\n  - mandu\ncssclasses:\n  - largura-total\nmodified: 2026-12-13T12:00:00Z\n---\n\n# Nota de teste\n\n> [!note] Título do callout\n> Corpo do callout com [[outra nota|apelido]].\n\nTexto com ==realce==, %%comentário oculto%%, $x^2$ e nota de rodapé[^1].\n\n[^1]: Rodapé.\n\nParágrafo com block id. ^abc123\n\n#tag-inline e [[pasta/nota]] e ![[imagem.png]]\n";
    assert_eq!(save(nota), nota);
}

#[test]
fn blocos_joaju_e_dataview_e_templater_sobrevivem_ao_save() {
    // Sintaxe que o Mandu não interpreta não pode ser reescrita ao salvar:
    // blocos do joaju-obsidian, Dataview e Templater passam intactos.
    let nota = "---\nmodified: 2026-12-13T12:00:00Z\n---\n\n```pedtools\nid pai mae sexo\n1 0 0 1\n```\n\n```dataview\nLIST FROM #pesquisa\n```\n\nData: <% tp.date.now() %>\n";
    assert_eq!(save(nota), nota);
}

#[test]
fn gap_nota_sem_frontmatter_ganha_frontmatter_ao_salvar() {
    // GAP: nota pura do Obsidian sem frontmatter ganha um bloco
    // `modified:` ao salvar na TUI/GUI/server. O mobile não faz isso.
    // Reescrita agressiva para quem só quer editar texto.
    let nota = "# Só texto\n\nSem frontmatter nenhum.\n";
    let salvo = save(nota);
    assert_eq!(
        salvo,
        format!("---\nmodified: {TS}\n---\n\n{nota}"),
        "diff atual documentado: frontmatter injetado"
    );
}

#[test]
fn gap_modificado_eh_renomeado_para_modified() {
    // GAP: chave em português é reescrita para inglês ao salvar.
    let nota = "---\ntitle: X\nmodificado: 2026-01-01T00:00:00Z\n---\n\nCorpo.\n";
    let salvo = save(nota);
    assert!(salvo.contains(&format!("modified: {TS}")));
    assert!(!salvo.contains("modificado:"));
}

#[test]
fn gap_crlf_vira_lf_ao_salvar() {
    // GAP menor: nota criada no Windows (Obsidian/Lisi) tem CRLF
    // convertido para LF no primeiro save. Conteúdo preservado,
    // bytes não.
    let nota = "---\r\nmodified: 2026-12-13T12:00:00Z\r\n---\r\n\r\nCorpo.\r\n";
    let salvo = save(nota);
    assert!(!salvo.contains('\r'));
    assert!(salvo.contains("Corpo.\n"));
}

#[test]
fn gap_linhas_em_branco_antes_do_frontmatter_duplicam_o_bloco() {
    // GAP: a leitura (vault) ignora linhas em branco antes do `---` e
    // reconhece o frontmatter, mas o hook de salvamento exige `---` no
    // byte zero e injeta um segundo bloco na frente.
    let nota = "\n---\ntitle: X\n---\n\nCorpo.\n";
    let lida = Vault::parse_note_content(Path::new("x.md"), nota);
    assert_eq!(lida.title, "X");
    let salvo = save(nota);
    assert_eq!(
        salvo.matches("---").count(),
        4,
        "dois blocos de frontmatter após o save: {salvo}"
    );
}

#[test]
fn gap_separador_tematico_no_inicio_vira_frontmatter() {
    // GAP: nota que começa com separador temático `---` e tem outro
    // `---` adiante é tratada como frontmatter pelo hook, que injeta
    // `modified:` no meio do texto.
    let nota = "---\n\nTexto entre separadores.\n\n---\n\nFim.\n";
    let salvo = save(nota);
    assert!(
        salvo.contains(&format!("modified: {TS}")),
        "modified injetado fora de frontmatter: {salvo}"
    );
}

#[test]
fn wikilinks_alias_e_pasta_sao_extraidos() {
    let links = extract_wikilinks("[[nota]] [[outra|apelido]] [[pasta/fundo]]");
    assert_eq!(links.len(), 3);
    assert_eq!(links[0].target, "nota");
    assert_eq!(links[1].target, "outra");
    assert_eq!(links[1].alias.as_deref(), Some("apelido"));
    assert_eq!(links[2].target, "pasta/fundo");
}

#[test]
fn gap_wikilink_heading_bloco_e_embed_nao_sao_decompostos() {
    // GAP: [[nota#heading]], [[nota#^bloco]] e ![[embed]] não são
    // decompostos; o alvo inclui o fragmento e o embed vira link
    // comum. Resolução de link e backlinks tratam fragmento como
    // parte do nome da nota.
    let links = extract_wikilinks("[[nota#Seção]] [[nota#^abc123]] ![[imagem.png]]");
    assert_eq!(links[0].target, "nota#Seção");
    assert_eq!(links[1].target, "nota#^abc123");
    assert_eq!(links[2].target, "imagem.png");
}

#[test]
fn gap_tags_inline_nao_sao_indexadas() {
    // GAP: só tags do frontmatter entram no índice; #tag no corpo,
    // que o Obsidian indexa, é ignorada.
    let nota = "---\ntags:\n  - do-frontmatter\n---\n\nCorpo com #tag-inline e #outra/tag.\n";
    let parsed = Vault::parse_note_content(Path::new("x.md"), nota);
    assert_eq!(parsed.tags, vec!["do-frontmatter".to_string()]);
}

#[test]
fn aliases_ficam_no_frontmatter_mas_nao_sao_lidos() {
    // GAP: `aliases` (recurso central do Obsidian para resolução de
    // link) é preservado no arquivo, mas o Mandu não o lê: Note não
    // tem campo de aliases e a resolução não os considera.
    let nota = "---\ntitle: Título\naliases:\n  - Apelido\n---\n\nCorpo.\n";
    let parsed = Vault::parse_note_content(Path::new("x.md"), nota);
    assert_eq!(parsed.title, "Título");
    assert!(
        parsed
            .frontmatter_json
            .as_deref()
            .is_some_and(|j| j.contains("Apelido")),
        "alias só existe dentro do JSON cru do frontmatter"
    );
    assert_eq!(
        save(nota),
        nota.replace("---\n\nCorpo", &format!("modified: {TS}\n---\n\nCorpo"))
    );
}

const NOTA_TATUPEBA: &str = "---\ntitle: \"Um artigo qualquer\"\nauthors:\n  - \"[[Silva, Maria]]\"\nyear: 2024\ncitekey: silva2024artigo\ndoi: \"10.0000/exemplo\"\ncollections:\n  - \"Pesquisa\"\ntags:\n  - referencia_zotero\n  - zot_metodo\n---\n\n# Um artigo qualquer\n\n> [!abstract] **Informações e Links**\n> **Autores:** [[Silva, Maria]]\n> **Publicado em:** 2024\n> **Links:** [Abrir no Zotero](zotero://select/library/items/ABCD1234)\n\n## Resumo\nTexto do resumo.\n";

#[test]
fn referencia_tatupeba_eh_lida_e_sobrevive_ao_save() {
    // Formato gerado pelo tatupeba (src/markdown.js): sem tipo/type,
    // autores como wikilinks no YAML, callout [!abstract], links
    // zotero://. Em refs/ o Mandu reconhece e extrai.
    let parsed = Vault::parse_note_content(Path::new("refs/@silva2024artigo.md"), NOTA_TATUPEBA);
    let referencia = extract_reference_from_note(&parsed).expect("referência reconhecida em refs/");
    assert_eq!(referencia.citekey, "silva2024artigo");
    assert_eq!(referencia.doi.as_deref(), Some("10.0000/exemplo"));
    assert_eq!(referencia.year, Some(2024));
    assert_eq!(referencia.collections, vec!["Pesquisa".to_string()]);

    // Save preserva tudo, só acrescenta `modified:` ao frontmatter.
    let salvo = save(NOTA_TATUPEBA);
    assert!(salvo.contains(&format!("modified: {TS}")));
    assert!(salvo.ends_with("## Resumo\nTexto do resumo.\n"));
}

#[test]
fn gap_referencia_tatupeba_fora_de_refs_nao_eh_reconhecida() {
    // GAP: sem tipo/type no frontmatter (o tatupeba não emite), o
    // reconhecimento depende do caminho refs/. A mesma nota em outra
    // pasta some do sistema de referências.
    let parsed =
        Vault::parse_note_content(Path::new("biblioteca/silva2024artigo.md"), NOTA_TATUPEBA);
    assert!(extract_reference_from_note(&parsed).is_none());
}

#[test]
fn gap_nomes_de_bloco_joaju_obsidian_nao_batem_com_mandu() {
    // GAP: o joaju-obsidian registra pedtools, kinship2, d2, plantuml,
    // graphviz, openchemlib, openbabel, table. O preview do Mandu
    // reconhece pedigree, chem, lirica, wireframe, sequence, graph,
    // typst, unfurl, svg, d2, mermaid, graphviz, table. Nota escrita
    // no Obsidian com ```pedtools não vira bloco no Mandu, e nota do
    // Mandu com ```pedigree não renderiza no Obsidian.
    let obsidian = "```pedtools\nid pai mae sexo\n1 0 0 1\n```\n";
    let segmentos = PreviewEngine::parse_preview_segments(obsidian, None).unwrap();
    assert!(
        segmentos
            .iter()
            .all(|s| matches!(s, PreviewSegment::Text(_))),
        "pedtools não é bloco reconhecido no Mandu: {segmentos:?}"
    );

    let mandu = "```pedigree\nid pai mae sexo\n1 0 0 1\n```\n";
    let segmentos = PreviewEngine::parse_preview_segments(mandu, None).unwrap();
    assert!(
        segmentos
            .iter()
            .any(|s| matches!(s, PreviewSegment::SvgBlock { .. })),
        "pedigree é o nome que só o Mandu conhece: {segmentos:?}"
    );
}
