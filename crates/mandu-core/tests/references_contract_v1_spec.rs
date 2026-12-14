//! Spec #64 (#83): contrato de referências bibliográficas v1 — modelo
//! completo, extratos ancorados, diagnósticos, sintaxe de citação,
//! picker em três passos e migração de `@citekey` soltas.

use mandu_core::citations::{
    migrate_bare_citations, parse_citations, resolve_page, CitationPicker, PageChoice, PickerMode,
    PickerStep,
};
use mandu_core::config::ManduConfig;
use mandu_core::refs::{parse_reference, ReferenceDiagnostic, ReferenceIndex};
use mandu_core::vault::Vault;
use std::path::Path;

const REF_COMPLETA: &str = r#"---
type: reference
referencia_contrato: 1
citekey: silvaEducacaoPopular2024
citekeys_anteriores:
  - silva2024
zotero_key: ABCD1234
zotero_version: 42
title: Educação popular e território
authors:
  - family: Silva
    given: João Pedro
  - literal: Organização Mundial da Saúde
editors:
  - family: Santos
    given: Maria
year: 2024
item_type: book
publisher: Editora Exemplo
place: Florianópolis
isbn: 978-85-000-0000-0
collections:
  - Pesquisa/Educação
tags:
  - referencia_zotero
campo_desconhecido: preservado
modified: 2026-12-13T16:00:00Z
---

# Educação popular e território

## Extratos

> [!quote]+ Extrato · p. 42 · cor: amarelo · [abrir no PDF](zotero://open-pdf/library/items/WXYZ9876?page=43)
> O território não é cenário da prática educativa, é parte dela.
>
> Ligar com o capítulo 2 da dissertação.
^extrato-EFGH5678

> [!warning]+ Extrato removido no Zotero em 2026-12-13 · p. 9
> Texto de extrato apagado na origem.
^extrato-IJKL9012
"#;

fn nota(path: &str, content: &str) -> mandu_core::vault::Note {
    Vault::parse_note_content(Path::new(path), content)
}

#[test]
fn config_references_dir_vira_lista() {
    let lista: ManduConfig = toml::from_str("[references]\ndir = [\"refs\", \"bibliografia\"]\n")
        .expect("toml com lista");
    assert_eq!(lista.references.dir, vec!["refs", "bibliografia"]);

    // String única legada de configuração continua carregando, como lista de um.
    let unica: ManduConfig =
        toml::from_str("[references]\ndir = \"bibliografia\"\n").expect("toml com string");
    assert_eq!(unica.references.dir, vec!["bibliografia"]);

    let vazia: ManduConfig = toml::from_str("").expect("toml vazio");
    assert!(vazia.references.dir.is_empty());
}

#[test]
fn modelo_completo_e_reconhecimento() {
    let n = nota("refs/silvaEducacaoPopular2024.md", REF_COMPLETA);
    let r = parse_reference(&n).expect("referência completa");
    assert_eq!(r.citekey, "silvaEducacaoPopular2024");
    assert_eq!(r.previous_citekeys, vec!["silva2024"]);
    assert_eq!(r.zotero_key, "ABCD1234");
    assert_eq!(r.zotero_version, Some(42));
    assert_eq!(r.authors.len(), 2);
    assert_eq!(r.authors[0].family.as_deref(), Some("Silva"));
    assert_eq!(r.authors[0].given.as_deref(), Some("João Pedro"));
    assert_eq!(
        r.authors[1].literal.as_deref(),
        Some("Organização Mundial da Saúde")
    );
    assert_eq!(r.editors.len(), 1);
    assert_eq!(r.year, Some(2024));
    assert_eq!(r.item_type.as_deref(), Some("book"));
    assert_eq!(r.collections, vec!["Pesquisa/Educação"]);
    // Campo desconhecido preservado no bruto.
    assert!(r
        .raw_frontmatter_json
        .as_deref()
        .is_some_and(|j| j.contains("campo_desconhecido")));

    // Reconhecimento pela rede de segurança: citekey + zotero_key, fora de refs/.
    let solta = nota(
        "notas/qualquer.md",
        "---\ncitekey: santos2023\nzotero_key: ZZZZ9999\ntitle: Solta\n---\n",
    );
    assert!(parse_reference(&solta).is_some());

    // Pasta sozinha NÃO reconhece mais (contrato 3.2): sem type nem par de chaves.
    let so_pasta = nota("refs/legada.md", "---\ntitle: Legada\nano: 2020\n---\n");
    assert!(parse_reference(&so_pasta).is_none());
}

#[test]
fn extratos_ancorados_indexados() {
    let n = nota("refs/silvaEducacaoPopular2024.md", REF_COMPLETA);
    let r = parse_reference(&n).expect("referência");
    assert_eq!(r.excerpts.len(), 2);
    let ex = &r.excerpts[0];
    assert_eq!(ex.key, "EFGH5678");
    assert_eq!(ex.anchor, "extrato-EFGH5678");
    assert_eq!(ex.page_label.as_deref(), Some("42"));
    assert_eq!(ex.page_index, Some(43));
    assert_eq!(ex.color.as_deref(), Some("amarelo"));
    assert!(ex.text.contains("O território não é cenário"));
    assert_eq!(
        ex.comment.as_deref(),
        Some("Ligar com o capítulo 2 da dissertação.")
    );
    assert!(!ex.removed);

    let removido = &r.excerpts[1];
    assert!(removido.removed);
    assert_eq!(removido.page_label.as_deref(), Some("9"));
}

#[test]
fn diagnosticos_citekey_ausente_e_duplicada() {
    // type: reference sem citekey: erro reportado, chave nunca inventada.
    let sem_chave = nota(
        "refs/semchave.md",
        "---\ntype: reference\nzotero_key: QWER1234\ntitle: Sem chave\n---\n",
    );
    let index = ReferenceIndex::from_notes(&[sem_chave]);
    assert!(index.references.is_empty());
    assert!(index.diagnostics.iter().any(|d| matches!(
        d,
        ReferenceDiagnostic::MissingCitekey { path } if path.contains("semchave")
    )));

    // Duplicada: duas notas com a mesma citekey — erro com os dois caminhos.
    let a = nota("refs/a.md", REF_COMPLETA);
    let mut dup_content = REF_COMPLETA.replace("zotero_key: ABCD1234", "zotero_key: OUTRA999");
    dup_content = dup_content.replace("citekeys_anteriores:\n  - silva2024\n", "");
    let b = nota("refs/b.md", &dup_content);
    let index = ReferenceIndex::from_notes(&[a, b]);
    assert!(index.diagnostics.iter().any(|d| matches!(
        d,
        ReferenceDiagnostic::DuplicateCitekey { citekey, .. } if citekey == "silvaEducacaoPopular2024"
    )));

    // Alias resolve para a referência atual.
    let unica = nota("refs/a.md", REF_COMPLETA);
    let index = ReferenceIndex::from_notes(&[unica]);
    assert!(index.diagnostics.is_empty());
    assert_eq!(
        index.resolve("silva2024").map(|r| r.citekey.as_str()),
        Some("silvaEducacaoPopular2024")
    );
    assert!(index.is_outdated_alias("silva2024"));
    assert!(index
        .resolve_excerpt("silvaEducacaoPopular2024", "EFGH5678")
        .is_some());
}

#[test]
fn sintaxe_de_citacao_secao6() {
    let doc = "Texto [@silva2024, p. 42] e @santos2023 narra, [-@silva2024] suprime, \
               [@silva2024#^extrato-EFGH5678, page=none] sem página, \
               ![@silva2024#^extrato-EFGH5678] direto e [@a2020; @b2021] múltipla. \
               E-mail ana@exemplo.com não é citação.";
    let known: Vec<String> = ["silva2024", "santos2023", "a2020", "b2021"]
        .iter()
        .map(ToString::to_string)
        .collect();
    let cites = parse_citations(doc, &known);
    assert_eq!(cites.len(), 7, "{cites:?}");

    let simples = &cites[0];
    assert_eq!(simples.citekey, "silva2024");
    assert_eq!(simples.locator.as_deref(), Some("p. 42"));
    assert!(!simples.narrative);

    assert!(cites[1].narrative);
    assert_eq!(cites[1].citekey, "santos2023");
    assert!(cites[2].suppress_author);
    assert_eq!(cites[3].excerpt_key.as_deref(), Some("EFGH5678"));
    assert_eq!(cites[3].page, Some(PageChoice::None));
    assert!(cites[4].direct);
    assert_eq!(cites[5].citekey, "a2020");
    assert_eq!(cites[6].citekey, "b2021");
}

#[test]
fn precedencia_de_pagina_secao63() {
    let n = nota("refs/a.md", REF_COMPLETA);
    let index = ReferenceIndex::from_notes(&[n]);
    let r = index.resolve("silvaEducacaoPopular2024").expect("ref");
    let ex = &r.excerpts[0];

    // Padrão: página do extrato.
    let cit = parse_citations(
        "[@silvaEducacaoPopular2024#^extrato-EFGH5678]",
        std::slice::from_ref(&r.citekey),
    );
    assert_eq!(
        resolve_page(false, &cit[0], Some(ex)).as_deref(),
        Some("42")
    );
    // Documento desligou: some.
    assert_eq!(resolve_page(true, &cit[0], Some(ex)), None);
    // page=auto reativa mesmo com documento desligado.
    let auto = parse_citations(
        "[@silvaEducacaoPopular2024#^extrato-EFGH5678, page=auto]",
        std::slice::from_ref(&r.citekey),
    );
    assert_eq!(
        resolve_page(true, &auto[0], Some(ex)).as_deref(),
        Some("42")
    );
    // Valor arbitrário sempre vence.
    let arb = parse_citations(
        "[@silvaEducacaoPopular2024#^extrato-EFGH5678, page=137]",
        std::slice::from_ref(&r.citekey),
    );
    assert_eq!(
        resolve_page(false, &arb[0], Some(ex)).as_deref(),
        Some("137")
    );
}

#[test]
fn picker_tres_passos_monta_sintaxe() {
    let n = nota("refs/a.md", REF_COMPLETA);
    let index = ReferenceIndex::from_notes(&[n]);
    let mut picker = CitationPicker::new(index.references.clone(), None);
    assert_eq!(picker.step, PickerStep::Reference);

    picker.query = "educação".to_string();
    picker.refresh_results();
    assert_eq!(picker.results.len(), 1);
    // Busca também por autor e ano.
    picker.query = "silva 2024".to_string();
    picker.refresh_results();
    assert_eq!(picker.results.len(), 1);

    picker.choose_reference(0).expect("escolhe referência");
    assert_eq!(picker.step, PickerStep::ExcerptPage);
    // Página pré-preenchida com a do extrato escolhido.
    picker.choose_excerpt(0).expect("escolhe extrato");
    assert_eq!(picker.page.as_deref(), Some("42"));

    picker.mode = PickerMode::ExcerptReference;
    assert_eq!(
        picker.build_syntax(),
        "[@silvaEducacaoPopular2024#^extrato-EFGH5678]"
    );

    picker.mode = PickerMode::Direct;
    assert_eq!(
        picker.build_syntax(),
        "![@silvaEducacaoPopular2024#^extrato-EFGH5678]"
    );

    // Remover a página emite page=none.
    picker.mode = PickerMode::ExcerptReference;
    picker.toggle_page_off();
    assert_eq!(
        picker.build_syntax(),
        "[@silvaEducacaoPopular2024#^extrato-EFGH5678, page=none]"
    );

    // Sem extrato: citação simples; narrativa é a forma solta.
    let mut simples = CitationPicker::new(index.references.clone(), None);
    simples.choose_reference(0).expect("ref");
    simples.choose_no_excerpt();
    assert_eq!(simples.build_syntax(), "[@silvaEducacaoPopular2024]");
    simples.narrative = true;
    assert_eq!(simples.build_syntax(), "@silvaEducacaoPopular2024");

    // Voltar: do passo de modo ao de extrato, e dele ao de referência.
    simples.back();
    assert_eq!(simples.step, PickerStep::ExcerptPage);
    simples.back();
    assert_eq!(simples.step, PickerStep::Reference);
}

#[test]
fn picker_respeita_pagina_oculta_do_documento() {
    // Contrato 6.3 como padrão do picker (#91): documento com
    // `referencias.pagina: ocultar` faz a citação nascer sem página;
    // restaurar a página no picker emite `page=auto`.
    let n = nota("refs/a.md", REF_COMPLETA);
    let index = ReferenceIndex::from_notes(&[n]);

    let mut picker = CitationPicker::new(index.references.clone(), None);
    picker.doc_hides_pages = true;
    picker.choose_reference(0).expect("escolhe referência");
    picker.choose_excerpt(0).expect("escolhe extrato");
    picker.mode = PickerMode::ExcerptReference;
    assert_eq!(
        picker.build_syntax(),
        "[@silvaEducacaoPopular2024#^extrato-EFGH5678, page=none]"
    );

    // Restaurar a página reativa explicitamente com page=auto.
    picker.toggle_page_off();
    assert_eq!(
        picker.build_syntax(),
        "[@silvaEducacaoPopular2024#^extrato-EFGH5678, page=auto]"
    );

    // Sem extrato, a citação simples também nasce sem página.
    let mut simples = CitationPicker::new(index.references.clone(), None);
    simples.doc_hides_pages = true;
    simples.choose_reference(0).expect("ref");
    simples.choose_no_excerpt();
    assert_eq!(
        simples.build_syntax(),
        "[@silvaEducacaoPopular2024, page=none]"
    );

    // Sem o padrão do documento, nada muda: página do extrato implícita.
    let mut padrao = CitationPicker::new(index.references.clone(), None);
    padrao.choose_reference(0).expect("ref");
    padrao.choose_excerpt(0).expect("extrato");
    padrao.mode = PickerMode::ExcerptReference;
    assert_eq!(
        padrao.build_syntax(),
        "[@silvaEducacaoPopular2024#^extrato-EFGH5678]"
    );
}

#[test]
fn migracao_de_citacoes_soltas_com_relatorio() {
    let doc = "Como mostra @silva2024 no capítulo e [@santos2023] já citado.\n\
               Fale com ana@exemplo.com ou veja `@silva2024` no código.\n\
               ```\n@silva2024 em bloco de código fica.\n```\n\
               Outra menção a @silva2024 aqui.";
    let known: Vec<String> = vec!["silva2024".to_string(), "santos2023".to_string()];
    let (novo, report) = migrate_bare_citations(doc, &known);
    assert!(novo.contains("Como mostra [@silva2024] no capítulo"));
    assert!(novo.contains("Outra menção a [@silva2024] aqui."));
    assert!(novo.contains("ana@exemplo.com"));
    assert!(novo.contains("`@silva2024` no código"));
    assert!(novo.contains("@silva2024 em bloco de código fica."));
    assert_eq!(report.len(), 2);
    assert_eq!(report[0].citekey, "silva2024");
    assert_eq!(report[0].line, 1);
    assert_eq!(report[1].line, 6);
}
