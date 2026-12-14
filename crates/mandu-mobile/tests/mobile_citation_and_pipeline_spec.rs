use mandu_core::refs::ReferenceMd;
use mandu_mobile::components::preview::markdown_to_html_with_refs;
use mandu_mobile::state::MobileState;
use std::fs;
use tempfile::tempdir;

#[test]
fn test_mobile_state_citation_picker_and_filtering() {
    let dir = tempdir().expect("tempdir");
    let vault_path = dir.path().to_path_buf();
    let note_path = vault_path.join("artigo_mobile.md");
    let content = r#"---
title: "Artigo Mobile"
ref_collections:
  - "Tese Doutorado"
---
Redigindo introdução no celular:
"#;
    fs::write(&note_path, content).expect("write note");

    let mut state = MobileState::new(&vault_path);

    // Inserir referências no banco do MobileState
    let ref1 = ReferenceMd {
        citekey: "silva2024".to_string(),
        note_path: "refs/silva2024.md".to_string(),
        doi: None,
        title: "Fisiologia Respiratória".to_string(),
        authors_json: Some("Silva, João".to_string()),
        year: Some(2024),
        csl_yaml: None,
        collections: vec!["Tese Doutorado".to_string()],
    };
    let ref2 = ReferenceMd {
        citekey: "santos2023".to_string(),
        note_path: "refs/santos2023.md".to_string(),
        doi: None,
        title: "Algoritmos Distribuídos".to_string(),
        authors_json: Some("Santos, Carlos".to_string()),
        year: Some(2023),
        csl_yaml: None,
        collections: vec!["Sistemas Distribuídos".to_string()],
    };

    if let Some(ref db) = state.db {
        db.index_reference(&ref1).unwrap();
        db.index_reference(&ref2).unwrap();
    }

    // 1. Abrir seletor de citações
    assert!(!state.show_citation_modal);
    state.open_citation_picker();

    assert!(state.show_citation_modal, "Modal deve abrir");
    assert!(
        state.citation_filter_collections,
        "Deve filtrar por coleções da nota ativa por padrão"
    );
    assert_eq!(
        state.allowed_collections,
        Some(vec!["Tese Doutorado".to_string()])
    );
    assert_eq!(
        state.citation_results.len(),
        1,
        "Deve conter apenas a referência da coleção"
    );
    assert_eq!(state.citation_results[0].citekey, "silva2024");

    // 2. Alternar filtro para todas as referências
    state.toggle_citation_filter();
    assert!(
        !state.citation_filter_collections,
        "Filtro deve estar desativado para exibir todas"
    );
    assert_eq!(state.citation_results.len(), 2);

    // 3. Inserir citação pelo fluxo do picker do core (#91):
    // referência -> sem extrato -> insere a sintaxe do contrato.
    state.toggle_citation_filter();
    assert!(state.citation_filter_collections);
    assert_eq!(state.citation_results.len(), 1);
    state.citation_choose_reference(0);
    state.citation_choose_no_excerpt();
    assert_eq!(state.citation_syntax_preview(), "[@silva2024]");
    state.insert_citation_from_picker();
    assert!(
        !state.show_citation_modal,
        "Modal deve fechar após inserção"
    );
    assert!(state.is_dirty, "Estado deve marcar buffer como dirty");
    assert!(
        state.buffer.contains("[@silva2024]"),
        "Buffer deve conter a sintaxe do contrato: {}",
        state.buffer
    );
}

#[test]
fn test_mobile_preview_pipeline_integration() {
    let dir = tempdir().expect("tempdir");
    let vault_path = dir.path().to_path_buf();
    let note_path = vault_path.join("nota_preview.md");
    let content = r#"---
title: "Nota Mobile Preview"
---
%%comentário confidencial que deve ser expurgado%%
Texto com citação: @silva2024.
"#;
    fs::write(&note_path, content).expect("write note");

    let state = MobileState::new(&vault_path);

    let ref1 = ReferenceMd {
        citekey: "silva2024".to_string(),
        note_path: "refs/silva2024.md".to_string(),
        doi: None,
        title: "Fisiologia Respiratória".to_string(),
        authors_json: Some("Silva, João".to_string()),
        year: Some(2024),
        csl_yaml: None,
        collections: vec![],
    };
    if let Some(ref db) = state.db {
        let _ = db.index_reference(&ref1);
    }

    let refs_map = state.get_references_map();
    let html = markdown_to_html_with_refs(content, refs_map.as_ref());

    assert!(
        !html.contains("comentário confidencial que deve ser expurgado"),
        "Esteira Joaju deve expurgar comentários Obsidian do HTML final"
    );
    assert!(
        html.contains("Silva, João") || html.contains("silva2024"),
        "Esteira Joaju deve resolver citação no HTML: {html}"
    );
}

#[test]
fn test_mutation_mobile_citation_modal_close_and_search_filter() {
    let dir = tempdir().expect("tempdir");
    let vault_path = dir.path().to_path_buf();
    let note_path = vault_path.join("nota_sem_filtro.md");
    let content = "Texto sem colecoes declaradas no frontmatter.";
    fs::write(&note_path, content).expect("write note");

    let mut state = MobileState::new(&vault_path);

    let ref1 = ReferenceMd {
        citekey: "silva2024".to_string(),
        note_path: "refs/silva2024.md".to_string(),
        doi: None,
        title: "Fisiologia Respiratória".to_string(),
        authors_json: Some("Silva, João".to_string()),
        year: Some(2024),
        csl_yaml: None,
        collections: vec!["Colecao A".to_string()],
    };
    let ref2 = ReferenceMd {
        citekey: "santos2023".to_string(),
        note_path: "refs/santos2023.md".to_string(),
        doi: None,
        title: "Algoritmos Distribuídos".to_string(),
        authors_json: Some("Santos, Carlos".to_string()),
        year: Some(2023),
        csl_yaml: None,
        collections: vec!["Colecao B".to_string()],
    };

    if let Some(ref db) = state.db {
        let _ = db.index_reference(&ref1);
        let _ = db.index_reference(&ref2);
    }

    state.open_citation_picker();
    assert!(state.show_citation_modal);
    assert!(
        !state.citation_filter_collections,
        "Nota sem ref_collections deve abrir irrestrita"
    );
    assert_eq!(state.citation_results.len(), 2);

    // Filtrar por busca
    state.search_citations("Algoritmos");
    assert_eq!(state.citation_results.len(), 1);
    assert_eq!(state.citation_results[0].citekey, "santos2023");

    // Limpar busca
    state.search_citations("");
    assert_eq!(state.citation_results.len(), 2);

    // Fechar sem inserir
    state.close_citation_picker();
    assert!(!state.show_citation_modal);
    assert!(!state.is_dirty);
    assert_eq!(state.buffer, content);
}

#[test]
fn test_mutation_mobile_toolbar_citation_trigger() {
    let dir = tempdir().expect("tempdir");
    let vault_path = dir.path().to_path_buf();
    let mut state = MobileState::new(&vault_path);

    assert!(!state.show_citation_modal);
    state.apply_toolbar_action("cite");
    assert!(
        state.show_citation_modal,
        "Ação de toolbar 'cite' deve abrir o modal de citação"
    );
}

#[test]
fn test_mobile_preview_unified_joaju_pipeline() {
    use std::collections::HashMap;

    let content =
        "Nota com citação @araujo2025, wikilink [[Outra Nota]], tag #pesquisa e %%segredo%%.";
    let mut refs = HashMap::new();
    refs.insert(
        "araujo2025".to_string(),
        ReferenceMd {
            citekey: "araujo2025".to_string(),
            note_path: "refs/araujo2025.md".to_string(),
            doi: None,
            title: "Pesquisa em Rust".to_string(),
            authors_json: Some("Araújo, Ana".to_string()),
            year: Some(2025),
            csl_yaml: None,
            collections: vec![],
        },
    );

    let html = markdown_to_html_with_refs(content, Some(&refs));
    assert!(
        !html.contains("%%segredo%%"),
        "Comentário deve ser expurgado"
    );
    assert!(!html.contains("segredo"), "Comentário não deve vazar");
    assert!(html.contains("araujo2025"), "Citação deve estar presente");
    assert!(
        html.contains("internal-link"),
        "Wikilink deve gerar tag âncora interna"
    );
    assert!(html.contains("tag"), "Tag Obsidian deve ser renderizada");
}

#[test]
fn test_mobile_state_scans_custom_references_dir_from_config() {
    let dir = tempdir().expect("tempdir");
    let vault_path = dir.path().to_path_buf();

    // 1. Criar .mandu/config.toml com pasta customizada "bibliografia"
    let mandu_cfg_dir = vault_path.join(".mandu");
    fs::create_dir_all(&mandu_cfg_dir).expect("create .mandu");
    fs::write(
        mandu_cfg_dir.join("config.toml"),
        "[references]\ndir = \"bibliografia\"\n",
    )
    .expect("write config.toml");

    // 2. Criar nota de referência em bibliografia/olivier2024.md
    let bib_dir = vault_path.join("bibliografia");
    fs::create_dir_all(&bib_dir).expect("create bib_dir");
    let ref_content = r#"---
title: "Teoria da Complexidade"
ano: 2024
autores:
  - "Olivier, Marie"
---
Nota em diretório customizado.
"#;
    fs::write(bib_dir.join("olivier2024.md"), ref_content).expect("write ref note");

    // 3. Criar nota ativa
    let note_path = vault_path.join("artigo.md");
    fs::write(&note_path, "Texto com citação: ").expect("write note");

    // 4. Inicializar MobileState
    let mut state = MobileState::new(&vault_path);

    // 5. Abrir seletor de citações
    state.open_citation_picker();
    assert!(state.show_citation_modal);
    assert_eq!(state.citation_results.len(), 1);
    assert_eq!(state.citation_results[0].citekey, "olivier2024");
    assert_eq!(state.citation_results[0].title, "Teoria da Complexidade");
}

const REF_CONTRATO_MOBILE: &str = r#"---
type: reference
referencia_contrato: 1
citekey: silvaEducacaoPopular2024
zotero_key: ABCD1234
title: Educação popular e território
authors:
  - family: Silva
    given: João Pedro
year: 2024
collections:
  - Pesquisa/Educação
---

# Educação popular e território

## Extratos

> [!quote]+ Extrato · p. 42 · cor: amarelo · [abrir no PDF](zotero://open-pdf/library/items/WXYZ9876?page=43)
> O território não é cenário da prática educativa, é parte dela.
^extrato-EFGH5678
"#;

fn monta_vault_com_referencia(dir: &std::path::Path, artigo: &str) {
    let refs_dir = dir.join("refs");
    fs::create_dir_all(&refs_dir).expect("create refs");
    fs::write(
        refs_dir.join("silvaEducacaoPopular2024.md"),
        REF_CONTRATO_MOBILE,
    )
    .expect("write ref");
    // Nota inválida pelo contrato (type: reference sem citekey):
    // tem de aparecer só como diagnóstico, nunca como referência
    // citável com chave inventada pelo índice enxuto legado.
    fs::write(
        refs_dir.join("quebrada.md"),
        "---\ntype: reference\ntitle: Referência quebrada\n---\nSem citekey.\n",
    )
    .expect("write broken ref");
    fs::write(dir.join("artigo.md"), artigo).expect("write note");
}

#[test]
fn test_mobile_picker_contrato_extrato_direto_e_diagnosticos() {
    let dir = tempdir().expect("tempdir");
    let vault_path = dir.path().to_path_buf();
    monta_vault_com_referencia(
        &vault_path,
        "---\ntitle: \"A artigo de teste\"\n---\nTexto: ",
    );

    let mut state = MobileState::new(&vault_path);
    state.open_citation_picker();

    assert!(state.show_citation_modal);
    // A referência quebrada vira diagnóstico visível, nunca some.
    assert_eq!(state.reference_diagnostics.len(), 1);
    assert!(
        state.status.contains("diagnóstico"),
        "Status deve reportar o diagnóstico: {}",
        state.status
    );
    assert_eq!(state.citation_results.len(), 1);
    assert_eq!(
        state.citation_results[0].citekey,
        "silvaEducacaoPopular2024"
    );

    // Passo 2: extrato com a página pré-preenchida.
    state.citation_choose_reference(0);
    state.citation_choose_excerpt(0);
    assert_eq!(state.citation_page_text, "42");
    assert_eq!(
        state.citation_syntax_preview(),
        "[@silvaEducacaoPopular2024#^extrato-EFGH5678]"
    );

    // Passo 3: modo direto e inserção da sintaxe do contrato.
    state.citation_set_mode(mandu_core::citations::PickerMode::Direct);
    assert_eq!(
        state.citation_syntax_preview(),
        "![@silvaEducacaoPopular2024#^extrato-EFGH5678]"
    );
    state.insert_citation_from_picker();
    assert!(!state.show_citation_modal);
    assert!(state.is_dirty);
    assert!(
        state
            .buffer
            .contains("![@silvaEducacaoPopular2024#^extrato-EFGH5678]"),
        "Buffer deve conter a citação direta: {}",
        state.buffer
    );
}

#[test]
fn test_mobile_picker_pagina_oculta_do_documento() {
    let dir = tempdir().expect("tempdir");
    let vault_path = dir.path().to_path_buf();
    monta_vault_com_referencia(
        &vault_path,
        "---\ntitle: \"A artigo sem páginas\"\nreferencias:\n  pagina: ocultar\n---\nTexto: ",
    );

    let mut state = MobileState::new(&vault_path);
    state.open_citation_picker();
    state.citation_choose_reference(0);
    state.citation_choose_excerpt(0);

    // Padrão do documento (contrato 6.3): nasce sem página.
    assert_eq!(
        state.citation_syntax_preview(),
        "[@silvaEducacaoPopular2024#^extrato-EFGH5678, page=none]"
    );

    // Restaurar a página reativa com page=auto.
    state.citation_toggle_page_off();
    assert_eq!(
        state.citation_syntax_preview(),
        "[@silvaEducacaoPopular2024#^extrato-EFGH5678, page=auto]"
    );
}
