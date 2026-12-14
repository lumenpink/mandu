use egui::{Context, Event, Key, Modifiers, RawInput};
use mandu_core::refs::ReferenceMd;
use mandu_gui::ManduApp;
use std::fs;
use tempfile::tempdir;

#[test]
fn test_gui_citation_modal_open_filter_toggle_and_insert() {
    let dir = tempdir().expect("tempdir");
    let note_path = dir.path().join("artigo_gui.md");
    let content = r#"---
title: "Artigo GUI"
ref_collections:
  - "Tese Doutorado"
---
Redigindo introdução: 
"#;
    fs::write(&note_path, content).expect("write note");

    let mut app = ManduApp::new_with_vault(Some(dir.path().to_path_buf()), Some(note_path));

    let db = app.db.as_ref().expect("db deve estar ativo");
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
    db.index_reference(&ref1).unwrap();
    db.index_reference(&ref2).unwrap();

    let ctx = Context::default();

    // 1. Modal deve iniciar fechado
    assert!(!app.state.is_citation_open);

    // 2. Acionar Ctrl+R
    let input = RawInput {
        events: vec![Event::Key {
            key: Key::R,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        }],
        ..Default::default()
    };
    ctx.begin_pass(input);
    app.handle_shortcuts(&ctx);
    let _ = ctx.end_pass();

    assert!(
        app.state.is_citation_open,
        "Ctrl+R deve abrir o modal de citação na GUI"
    );
    assert!(
        app.citation.filter_by_collections,
        "Deve iniciar filtrando por coleções da nota"
    );
    assert_eq!(app.citation.results.len(), 1);
    assert_eq!(app.citation.results[0].citekey, "silva2024");

    // 3. Pressionar Tab para alternar para todas
    let input_tab = RawInput {
        events: vec![Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        ..Default::default()
    };
    ctx.begin_pass(input_tab);
    app.handle_shortcuts(&ctx);
    let _ = ctx.end_pass();

    assert!(
        !app.citation.filter_by_collections,
        "Tab deve alternar para todas as referências"
    );
    assert_eq!(app.citation.results.len(), 2);

    // 4. Enter avança pelos passos do picker do core (#91):
    // referência -> página/extrato -> modo -> insere e fecha.
    let press_enter = |app: &mut ManduApp| {
        let input_enter = RawInput {
            events: vec![Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            ..Default::default()
        };
        ctx.begin_pass(input_enter);
        app.handle_shortcuts(&ctx);
        let _ = ctx.end_pass();
    };

    press_enter(&mut app);
    assert!(
        app.state.is_citation_open,
        "Primeiro Enter só escolhe a referência e avança ao passo 2"
    );
    press_enter(&mut app);
    assert!(
        app.state.is_citation_open,
        "Segundo Enter confirma 'sem extrato' e avança ao passo 3"
    );
    press_enter(&mut app);

    assert!(
        !app.state.is_citation_open,
        "Terceiro Enter insere e fecha o modal"
    );
    assert!(app.is_dirty, "Buffer deve estar marcado como dirty");
    assert!(
        app.state.buffer.contains("[@silva2024]"),
        "Buffer deve conter a sintaxe do contrato inserida: {}",
        app.state.buffer
    );
}

#[test]
fn test_gui_citation_modal_escape_cancels_without_mutation() {
    let dir = tempdir().expect("tempdir");
    let note_path = dir.path().join("nota_esc.md");
    let content = "Texto original intacto.";
    fs::write(&note_path, content).expect("write note");

    let mut app = ManduApp::new_with_vault(Some(dir.path().to_path_buf()), Some(note_path));
    let ctx = Context::default();

    // Abrir modal com Ctrl+R
    let input_open = RawInput {
        events: vec![Event::Key {
            key: Key::R,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        }],
        ..Default::default()
    };
    ctx.begin_pass(input_open);
    app.handle_shortcuts(&ctx);
    let _ = ctx.end_pass();
    assert!(app.state.is_citation_open);

    // Cancelar com Escape
    let input_esc = RawInput {
        events: vec![Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        ..Default::default()
    };
    ctx.begin_pass(input_esc);
    app.handle_shortcuts(&ctx);
    let _ = ctx.end_pass();

    assert!(!app.state.is_citation_open, "Modal deve fechar no Escape");
    assert!(!app.is_dirty, "Não deve marcar como dirty");
    assert_eq!(app.state.buffer, content, "Buffer deve permanecer intacto");
}

#[test]
fn test_gui_citation_modal_query_search_and_no_collections_default() {
    let dir = tempdir().expect("tempdir");
    let note_path = dir.path().join("nota_sem_colecoes.md");
    let content = "Texto sem frontmatter de colecoes.";
    fs::write(&note_path, content).expect("write note");

    let mut app = ManduApp::new_with_vault(Some(dir.path().to_path_buf()), Some(note_path));
    let db = app.db.as_ref().expect("db deve estar ativo");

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
    db.index_reference(&ref1).unwrap();
    db.index_reference(&ref2).unwrap();

    let ctx = Context::default();

    // Abrir modal com Ctrl+R
    let input_open = RawInput {
        events: vec![Event::Key {
            key: Key::R,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        }],
        ..Default::default()
    };
    ctx.begin_pass(input_open);
    app.handle_shortcuts(&ctx);
    let _ = ctx.end_pass();

    assert!(app.state.is_citation_open);
    assert!(
        !app.citation.filter_by_collections,
        "Nota sem ref_collections deve abrir irrestrita por padrão"
    );
    assert_eq!(app.citation.results.len(), 2);

    // Buscar por "Algoritmos"
    app.search_citations("Algoritmos");
    assert_eq!(app.citation.results.len(), 1);
    assert_eq!(app.citation.results[0].citekey, "santos2023");

    // Limpar busca
    app.search_citations("");
    assert_eq!(app.citation.results.len(), 2);
}

#[test]
fn test_gui_preview_pipeline_integration_with_references() {
    let dir = tempdir().expect("tempdir");
    let note_path = dir.path().join("nota_preview.md");
    let content = r#"---
title: "Nota com Pipeline"
---
%%comentário confidencial expurgado%%
Citação no texto: @silva2024.
"#;
    fs::write(&note_path, content).expect("write note");

    let app = ManduApp::new_with_vault(Some(dir.path().to_path_buf()), Some(note_path));
    let db = app.db.as_ref().expect("db ativo");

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
    db.index_reference(&ref1).unwrap();

    let refs_map = app.get_references_map().expect("map de referências");
    assert!(refs_map.contains_key("silva2024"));

    let prepared =
        mandu_core::preview::prepare_markdown_pipeline(&app.state.buffer, Some(&refs_map));
    assert!(
        !prepared.contains("comentário confidencial expurgado"),
        "Pipeline Joaju deve expurgar comentários de Obsidian"
    );
    assert!(
        prepared.contains("Silva, João") || prepared.contains("silva2024"),
        "Pipeline Joaju deve processar referências: {prepared}"
    );
}

#[test]
fn test_gui_scans_custom_references_dir_from_config() {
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

    // 2. Criar nota em bibliografia/olivier2024.md
    let bib_dir = vault_path.join("bibliografia");
    fs::create_dir_all(&bib_dir).expect("create bib_dir");
    let ref_content = r#"---
title: "Teoria da Complexidade"
ano: 2024
autores:
  - "Olivier, Marie"
---
Nota em bibliografia.
"#;
    fs::write(bib_dir.join("olivier2024.md"), ref_content).expect("write ref note");

    let note_path = vault_path.join("artigo.md");
    fs::write(&note_path, "Texto com citação").expect("write note");

    // 3. Inicializar app desktop
    let mut app = ManduApp::new_with_vault(Some(vault_path), Some(note_path));

    // 4. Abrir modal com Ctrl+R
    let ctx = Context::default();
    let input_open = RawInput {
        events: vec![Event::Key {
            key: Key::R,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        }],
        ..Default::default()
    };
    ctx.begin_pass(input_open);
    app.handle_shortcuts(&ctx);
    let _ = ctx.end_pass();

    assert!(app.state.is_citation_open);
    assert_eq!(app.citation.results.len(), 1);
    assert_eq!(app.citation.results[0].citekey, "olivier2024");
    assert_eq!(app.citation.results[0].title, "Teoria da Complexidade");
}

#[test]
fn test_gui_citation_picker_contrato_extrato_e_diagnosticos() {
    let dir = tempdir().expect("tempdir");
    let vault_path = dir.path().to_path_buf();

    let refs_dir = vault_path.join("refs");
    fs::create_dir_all(&refs_dir).expect("create refs");
    let ref_content = r#"---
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
    fs::write(refs_dir.join("silvaEducacaoPopular2024.md"), ref_content).expect("write ref");
    // Nota inválida pelo contrato (type: reference sem citekey):
    // tem de aparecer só como diagnóstico, nunca como referência
    // citável com chave inventada pelo índice enxuto legado.
    fs::write(
        refs_dir.join("quebrada.md"),
        "---\ntype: reference\ntitle: Referência quebrada\n---\nSem citekey.\n",
    )
    .expect("write broken ref");

    let note_path = vault_path.join("artigo.md");
    fs::write(&note_path, "Texto: ").expect("write note");

    let mut app = ManduApp::new_with_vault(Some(vault_path), Some(note_path));
    let ctx = Context::default();

    let press = |app: &mut ManduApp, key: Key, modifiers: Modifiers| {
        let input = RawInput {
            events: vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }],
            ..Default::default()
        };
        ctx.begin_pass(input);
        app.handle_shortcuts(&ctx);
        let _ = ctx.end_pass();
    };

    // Abre o picker: a referência do contrato entra pela varredura e a
    // quebrada aparece como diagnóstico visível.
    press(&mut app, Key::R, Modifiers::COMMAND);
    assert!(app.state.is_citation_open);
    assert_eq!(app.citation.diagnostics.len(), 1);
    assert_eq!(app.citation.results.len(), 1);
    assert_eq!(app.citation.results[0].citekey, "silvaEducacaoPopular2024");

    // Enter: escolhe a referência; Enter: escolhe o extrato;
    // Enter: insere no modo referência do extrato e fecha.
    press(&mut app, Key::Enter, Modifiers::NONE);
    assert!(app.state.is_citation_open);
    press(&mut app, Key::Enter, Modifiers::NONE);
    assert!(app.state.is_citation_open);
    press(&mut app, Key::Enter, Modifiers::NONE);

    assert!(!app.state.is_citation_open, "Terceiro Enter insere e fecha");
    assert!(app.is_dirty);
    assert!(
        app.state
            .buffer
            .contains("[@silvaEducacaoPopular2024#^extrato-EFGH5678]"),
        "Buffer deve conter a sintaxe do contrato: {}",
        app.state.buffer
    );
}
