use mandu_mobile::components::preview::markdown_to_html;
use mandu_mobile::state::{MobileState, ViewMode};
use std::fs;
use tempfile::tempdir;

#[test]
fn test_mobile_state_initialization_and_scan() {
    let dir = tempdir().expect("temp dir");
    let vault_path = dir.path().to_path_buf();

    fs::write(vault_path.join("intro.md"), "# Introdução\nConteúdo aqui").expect("write intro");
    fs::write(vault_path.join("notas.md"), "# Minhas Notas\nOutro texto").expect("write notas");
    fs::write(vault_path.join("ignorar.txt"), "ignorar").expect("write txt");

    let state = MobileState::new(&vault_path);

    assert_eq!(state.notes.len(), 2);
    assert_eq!(state.view_mode, ViewMode::Editor);
    assert!(state.active_note.is_some());
    assert!(!state.buffer.is_empty());
}

#[test]
fn test_mobile_state_create_and_save_note() {
    let dir = tempdir().expect("temp dir");
    let vault_path = dir.path().to_path_buf();
    let mut state = MobileState::new(&vault_path);

    state.create_note("zettelkasten").expect("create note");
    assert_eq!(state.notes.len(), 1);
    assert_eq!(state.active_note.as_ref().unwrap().title, "zettelkasten");

    state.buffer.push_str("Nova ideia vinculada");
    state.is_dirty = true;
    state.save_current_note().expect("save note");

    assert!(!state.is_dirty);
    let saved = fs::read_to_string(vault_path.join("zettelkasten.md")).expect("read file");
    assert!(saved.contains("Nova ideia vinculada"));
    assert!(saved.ends_with('\n'), "Deve ter terminação POSIX newline");
}

#[test]
fn test_mobile_state_toolbar_actions() {
    let dir = tempdir().expect("temp dir");
    let mut state = MobileState::new(dir.path());

    state.apply_toolbar_action("wikilink");
    assert!(state.buffer.contains("[[nota]]"));

    state.apply_toolbar_action("heading");
    assert!(state.buffer.contains("# "));

    state.apply_toolbar_action("task");
    assert!(state.buffer.contains("- [ ] "));

    state.apply_toolbar_action("bold");
    assert!(state.buffer.contains("**negrito**"));

    state.apply_toolbar_action("math");
    assert!(state.buffer.contains("$formula$"));

    assert!(state.is_dirty);
}

#[test]
fn test_markdown_to_html_rendering() {
    let md = "# Título\n\nTexto com **negrito** e [link](https://2lp.in)\n\n- [ ] Tarefa";
    let html = markdown_to_html(md);

    assert!(html.contains("<h1>Título</h1>"));
    assert!(html.contains("<strong>negrito</strong>"));
    assert!(html.contains("https://2lp.in"));
    assert!(html.contains("type=\"checkbox\""));
}

#[test]
fn test_markdown_to_html_joaju_engines_and_figures() {
    // 1. Lírica
    let lirica_md = "```lirica\n%% titulo = Teste\nNo meio do caminho tinha uma pedra\n```";
    let lirica_html = markdown_to_html(lirica_md);
    assert!(lirica_html.contains("joaju-lirica-card"));
    assert!(lirica_html.contains("joaju-scansion"));

    // 2. Wireframe / Diagramas SVG
    let wireframe_md = "```wireframe\n[ Botão Primário ]\n```";
    let wireframe_html = markdown_to_html(wireframe_md);
    assert!(wireframe_html.contains("<svg"));
    assert!(wireframe_html.contains("joaju-diagram-block"));
    assert!(wireframe_html.contains("data-engine=\"wireframe\""));

    // 3. Cartões de código estruturados com data-language
    let code_md = "```rust\nfn main() {}\n```";
    let code_html = markdown_to_html(code_md);
    assert!(code_html.contains("joaju-code-block"));
    assert!(code_html.contains("data-language=\"rust\""));

    // 4. Figuras semânticas
    let fig_md = "![Diagrama Geral](https://2lp.in/fig.svg \"Arquitetura Geral\")";
    let fig_html = markdown_to_html(fig_md);
    assert!(fig_html.contains("<figure class=\"joaju-figure\">"));
    assert!(
        fig_html.contains("<figcaption class=\"joaju-figcaption\">Arquitetura Geral</figcaption>")
    );
}

#[test]
fn test_save_or_prompt_opens_modal_when_no_active_note() {
    let dir = tempdir().expect("temp dir");
    let mut state = MobileState::new(dir.path());
    state.active_note = None;
    state.buffer = "# Minha Ideia\nTexto incrível".to_string();
    state.is_dirty = true;

    assert!(!state.show_save_as_modal);
    let saved_immediately = state.save_or_prompt();
    assert!(
        !saved_immediately,
        "Sem nota ativa, não deve salvar diretamente"
    );
    assert!(state.show_save_as_modal, "Deve abrir o modal de salvamento");
    assert_eq!(state.suggested_title(), "Minha Ideia");

    let buf_copy = state.buffer.clone();
    state
        .create_note_with_content("Minha Ideia", &buf_copy)
        .expect("criar nota com conteudo");
    assert!(!state.show_save_as_modal);
    assert!(!state.is_dirty);
    assert!(state.active_note.is_some());
    assert_eq!(state.active_note.as_ref().unwrap().title, "Minha Ideia");

    let file_content = fs::read_to_string(dir.path().join("Minha Ideia.md")).expect("ler arquivo");
    assert!(file_content.contains("Texto incrível"));
}

#[test]
fn test_view_mode_split_transition_and_layout() {
    let dir = tempdir().expect("temp dir");
    let mut state = MobileState::new(dir.path());
    assert_eq!(state.view_mode, ViewMode::Editor);

    state.view_mode = ViewMode::Split;
    assert_eq!(state.view_mode, ViewMode::Split);

    state.buffer = "# Título no Split\nTexto em ambos os lados".to_string();
    state.is_dirty = true;

    state.view_mode = ViewMode::Preview;
    assert_eq!(state.view_mode, ViewMode::Preview);
    assert!(state.is_dirty);
    assert_eq!(state.buffer, "# Título no Split\nTexto em ambos os lados");

    state.view_mode = ViewMode::Split;
    assert_eq!(state.view_mode, ViewMode::Split);
}

#[test]
fn test_editor_lists_parsing_and_reordering() {
    use mandu_mobile::editor_lists::{
        ListKind, continue_smart_list, parse_list_prefix, reorder_all_ordered_lists,
    };

    // 1. Parsing
    let info = parse_list_prefix("  42. Item quarenta e dois").expect("deve detectar lista");
    assert_eq!(info.indent, "  ");
    assert_eq!(info.kind, ListKind::Ordered(42));

    // 2. Reordenação de lista simples
    let input = "1. Primeiro\n5. Segundo\n12. Terceiro\n";
    let reordered = reorder_all_ordered_lists(input);
    assert_eq!(reordered, "1. Primeiro\n2. Segundo\n3. Terceiro\n");

    // 3. Reordenação com indentação aninhada
    let nested = "1. Item A\n   8. Sub A1\n   2. Sub A2\n9. Item B\n";
    let reordered_nested = reorder_all_ordered_lists(nested);
    assert_eq!(
        reordered_nested,
        "1. Item A\n   1. Sub A1\n   2. Sub A2\n2. Item B\n"
    );

    // 4. Continuação inteligente
    let cont = continue_smart_list("1. Meu item");
    assert_eq!(cont, "1. Meu item\n2. ");

    // 5. Continuação em item vazio encerra a lista
    let closed = continue_smart_list("2. ");
    assert_eq!(closed, "");
}

#[test]
fn test_toolbar_ordered_list_and_reorder_actions() {
    let dir = tempdir().expect("temp dir");
    let mut state = MobileState::new(dir.path());

    state.apply_toolbar_action("ordered_list");
    assert!(state.buffer.contains("1. "));

    state.buffer = "1. A\n9. B\n4. C\n".to_string();
    state.apply_toolbar_action("reorder_list");
    assert_eq!(state.buffer, "1. A\n2. B\n3. C\n");
    assert_eq!(state.status, "✓ Listas reordenadas");
}

#[test]
fn test_switch_vault_path_dynamically() {
    let dir1 = tempdir().expect("temp dir 1");
    let dir2 = tempdir().expect("temp dir 2");

    fs::write(dir1.path().join("nota_cofre1.md"), "# Cofre 1").expect("write 1");
    fs::write(dir2.path().join("nota_cofre2.md"), "# Cofre 2").expect("write 2");

    let mut state = MobileState::new(dir1.path());
    assert_eq!(state.notes.len(), 1);
    assert_eq!(state.notes[0].title, "nota_cofre1");

    state.set_vault_path(dir2.path()).expect("trocar de cofre");
    assert_eq!(state.vault_path, dir2.path());
    assert_eq!(state.notes.len(), 1);
    assert_eq!(state.notes[0].title, "nota_cofre2");
    assert_eq!(state.active_note.as_ref().unwrap().title, "nota_cofre2");
    assert!(state.buffer.contains("# Cofre 2"));
}

#[test]
fn test_vault_recursive_scan_and_subfolder_creation() {
    let dir = tempdir().expect("temp dir");
    let vault_path = dir.path().to_path_buf();
    let sub = vault_path.join("projetos");
    fs::create_dir_all(&sub).expect("create subfolder");
    fs::write(sub.join("mandu.md"), "# Mandu Core").expect("write sub note");

    let mut state = MobileState::new(&vault_path);
    assert_eq!(state.notes.len(), 1);
    assert_eq!(state.notes[0].relative_path, "projetos/mandu.md");
    assert_eq!(state.notes[0].title, "mandu");

    let subfolders = state.available_subfolders();
    assert!(subfolders.contains(&"projetos".to_string()));

    state
        .create_note_in_folder("ideias", "mobile", "# Ideias Mobile")
        .expect("create in folder");

    assert!(vault_path.join("ideias/mobile.md").exists());
    let subfolders_after = state.available_subfolders();
    assert!(subfolders_after.contains(&"ideias".to_string()));
    assert_eq!(state.notes.len(), 2);
}

#[test]
fn test_resolve_default_vault_path_behavior() {
    let path = mandu_mobile::state::resolve_default_vault_path();
    assert!(!path.as_os_str().is_empty());
}

#[test]
fn test_smart_list_enter_continuation_and_cancellation() {
    use mandu_mobile::editor_lists::process_smart_list_input;

    // 1. Enter no fim de item com texto adiciona próximo número
    let old1 = "1. Primeiro item";
    let new1 = "1. Primeiro item\n";
    let res1 = process_smart_list_input(old1, new1);
    assert_eq!(res1, "1. Primeiro item\n2. ");

    // 2. Enter no meio de uma lista com itens posteriores
    let old2 = "1. Primeiro\n2. Segundo";
    let new2 = "1. Primeiro\n\n2. Segundo";
    let res2 = process_smart_list_input(old2, new2);
    assert_eq!(res2, "1. Primeiro\n2. \n3. Segundo");

    // 3. Enter em item vazio encerra a lista
    let old3 = "1. Primeiro\n2. ";
    let new3 = "1. Primeiro\n2. \n";
    let res3 = process_smart_list_input(old3, new3);
    assert_eq!(res3, "1. Primeiro\n\n");

    // 4. Checklist continua checklist
    let old4 = "- [ ] Comprar café";
    let new4 = "- [ ] Comprar café\n";
    let res4 = process_smart_list_input(old4, new4);
    assert_eq!(res4, "- [ ] Comprar café\n- [ ] ");

    // 5. Checklist vazia encerra ao dar Enter
    let old5 = "- [ ] ";
    let new5 = "- [ ] \n";
    let res5 = process_smart_list_input(old5, new5);
    assert_eq!(res5, "\n");
}

#[test]
fn test_smart_list_deletion_renumbers_remaining() {
    use mandu_mobile::editor_lists::process_smart_list_input;

    // Linha intermediária removida renumera a lista
    let old = "1. Um\n2. Dois\n3. Tres\n";
    let new = "1. Um\n3. Tres\n";
    let res = process_smart_list_input(old, new);
    assert_eq!(res, "1. Um\n2. Tres\n");
}

#[test]
fn test_toolbar_renumber_button_definition() {
    let toolbar_src = include_str!("../src/components/toolbar.rs");
    assert!(
        toolbar_src.contains("🔢 Renumerar") || toolbar_src.contains("Renumerar"),
        "Toolbar deve exibir botao claro de renumerar listas"
    );
    assert!(
        toolbar_src.contains("reorder_list"),
        "Acao do botao deve ser reorder_list"
    );
}
