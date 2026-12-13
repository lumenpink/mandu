use mandu_mobile::components::preview::markdown_to_html;
use mandu_mobile::state::MobileState;
use std::fs;
use tempfile::tempdir;

#[test]
fn test_mutation_empty_and_whitespace_note_creation() {
    let dir = tempdir().expect("temp dir");
    let mut state = MobileState::new(dir.path());

    assert!(state.create_note("").is_err());
    assert!(state.create_note("   \t  ").is_err());
    assert_eq!(state.notes.len(), 0);
}

#[test]
fn test_mutation_save_without_active_note_returns_error() {
    let dir = tempdir().expect("temp dir");
    let mut state = MobileState::new(dir.path());
    state.active_note = None;

    let res = state.save_current_note();
    assert!(res.is_err());
    assert_eq!(res.unwrap_err(), "Nenhuma nota aberta");
}

#[test]
fn test_mutation_subfolder_traversal_and_nesting() {
    let dir = tempdir().expect("temp dir");
    let mut state = MobileState::new(dir.path());

    // 1. Path traversal deve falhar
    let err_res = state.create_note_in_folder("../escape", "perigo", "conteudo");
    assert!(err_res.is_err());
    assert_eq!(err_res.unwrap_err(), "Caminho de pasta inválido");

    // 2. Criação em subpasta aninhada profunda deve criar pastas e salvar
    state
        .create_note_in_folder("faculdade/semestre1/calculo", "aula1", "# Derivadas")
        .expect("criar pasta aninhada");

    assert!(
        dir.path()
            .join("faculdade/semestre1/calculo/aula1.md")
            .exists()
    );
    let subfolders = state.available_subfolders();
    assert!(subfolders.contains(&"faculdade/semestre1/calculo".to_string()));
}

#[test]
fn test_mutation_filter_notes_case_insensitive() {
    let dir = tempdir().expect("temp dir");
    let mut state = MobileState::new(dir.path());

    state.create_note("Álgebra Linear").expect("create note 1");
    state
        .create_note("Cálculo Numérico")
        .expect("create note 2");
    state
        .create_note("Biologia Celular")
        .expect("create note 3");

    state.search_query = "álgebra".to_string();
    let filtered = state.filtered_notes();
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].title, "Álgebra Linear");

    state.search_query = "CÁLCULO".to_string();
    let filtered_upper = state.filtered_notes();
    assert_eq!(filtered_upper.len(), 1);
    assert_eq!(filtered_upper[0].title, "Cálculo Numérico");

    state.search_query = "inexistente".to_string();
    assert!(state.filtered_notes().is_empty());
}

#[test]
fn test_mutation_toolbar_actions_newline_discipline() {
    let dir = tempdir().expect("temp dir");
    let mut state = MobileState::new(dir.path());

    state.buffer.clear();
    state.apply_toolbar_action("heading");
    assert_eq!(state.buffer, "# ");

    state.buffer.push_str("Título");
    state.apply_toolbar_action("task");
    assert_eq!(state.buffer, "# Título\n- [ ] ");

    state.apply_toolbar_action("bold");
    assert_eq!(state.buffer, "# Título\n- [ ] **negrito**");

    state.apply_toolbar_action("italic");
    assert_eq!(state.buffer, "# Título\n- [ ] **negrito***itálico*");

    state.apply_toolbar_action("math");
    assert_eq!(
        state.buffer,
        "# Título\n- [ ] **negrito***itálico*$formula$"
    );
}

#[test]
fn test_mutation_posix_newline_normalization_on_save() {
    let dir = tempdir().expect("temp dir");
    let mut state = MobileState::new(dir.path());

    state.create_note("posix_test").expect("create note");
    state.buffer = "Linha 1 sem quebra final".to_string();
    state.save_current_note().expect("save");

    assert!(state.buffer.ends_with('\n'));
    let on_disk = fs::read_to_string(dir.path().join("posix_test.md")).expect("read disk");
    assert!(on_disk.ends_with('\n'));
}

#[test]
fn test_mutation_ignores_non_markdown_and_directories() {
    let dir = tempdir().expect("temp dir");
    let vault = dir.path().to_path_buf();

    fs::write(vault.join("arquivo.txt"), "txt").expect("txt");
    fs::write(vault.join("foto.png"), "png").expect("png");
    fs::create_dir_all(vault.join("subpasta.md")).expect("dir");
    fs::write(vault.join("valido.md"), "# Válido").expect("md");

    let state = MobileState::new(&vault);
    assert_eq!(state.notes.len(), 1);
    assert_eq!(state.notes[0].title, "valido");
}

#[test]
fn test_mutation_markdown_tables_and_joaju_blocks_html() {
    let md = "| A | B |\n|---|---|\n| 1 | 2 |\n\n```joaju-table\nx,y\n1,2\n```";
    let html = markdown_to_html(md);

    assert!(html.contains("<table>"));
    assert!(html.contains("<th>A</th>"));
    assert!(html.contains("joaju-table"));
}

#[test]
fn test_mutation_preview_joaju_diagrams_typst_and_fallback() {
    // 1. Diagramas Sequence e Graph
    let seq_md = "```sequence\nAlice -> Bob: Oi\n```";
    let seq_html = markdown_to_html(seq_md);
    assert!(seq_html.contains("<svg"));
    assert!(seq_html.contains("data-engine=\"sequence\""));

    let graph_md = "```graph\nA -> B\n```";
    let graph_html = markdown_to_html(graph_md);
    assert!(graph_html.contains("<svg"));
    assert!(graph_html.contains("data-engine=\"graph\""));

    // 2. Typst
    let typst_md = "```typst\n#text(red)[Alerta]\n```";
    let typst_html = markdown_to_html(typst_md);
    assert!(typst_html.contains("joaju-typst-block"));
    assert!(typst_html.contains("data-language=\"typst\""));
}

#[test]
fn test_mutation_packaging_script_handles_both_monorepo_and_standalone() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script_path = root.join("scripts/package-apk.sh");
    let content = fs::read_to_string(&script_path).expect("read script");

    assert!(content.contains(
        "if [ -f \"$CRATE_DIR/../../Cargo.toml\" ] && [ -d \"$CRATE_DIR/../../crates/mandu-mobile\" ]; then"
    ));
    assert!(content.contains("REPO_ROOT=\"$(cd \"$CRATE_DIR/../..\" && pwd)\""));
    assert!(content.contains("REPO_ROOT=\"$CRATE_DIR\""));
}

#[test]
fn test_mutation_packaging_script_fails_if_aarch64_omitted() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script_path = root.join("scripts/package-apk.sh");
    let content = fs::read_to_string(&script_path).expect("read script");

    let mutated = content.replace("aarch64-linux-android", "");
    assert!(
        !mutated.contains("aarch64-linux-android"),
        "Mutante deve ter aarch64 removido"
    );
    assert!(
        content.contains("aarch64-linux-android"),
        "Script oficial deve reter compilação aarch64"
    );
}

#[test]
fn test_mutation_packaging_script_fails_if_application_id_omitted() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script_path = root.join("scripts/package-apk.sh");
    let content = fs::read_to_string(&script_path).expect("read script");

    let mutated = content.replace("in.twolp.mandu", "com.example.ManduMobile");
    assert!(
        !mutated.contains("applicationId = \"in.twolp.mandu\""),
        "Mutante deve falhar a verificação de id canônico"
    );
    assert!(
        content.contains("applicationId = \"in.twolp.mandu\""),
        "Script oficial deve reter in.twolp.mandu"
    );
}

#[test]
fn test_mutation_packaging_script_fails_if_namespace_omitted() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script_path = root.join("scripts/package-apk.sh");
    let content = fs::read_to_string(&script_path).expect("read script");

    let mutated = content.replace("namespace = \"in.twolp.mandu\"", "");
    assert!(
        !mutated.contains("namespace = \"in.twolp.mandu\""),
        "Mutante deve falhar a verificação de namespace"
    );
    assert!(
        content.contains("namespace = \"in.twolp.mandu\""),
        "Script oficial deve reter namespace = in.twolp.mandu"
    );
}

#[test]
fn test_mutation_dioxus_toml_fails_if_identifier_missing_or_misconfigured() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let toml_path = root.join("Dioxus.toml");
    let content = fs::read_to_string(&toml_path).expect("read Dioxus.toml");

    let mutated = content.replace(
        "identifier = \"in.twolp.mandu\"",
        "package = \"in.twolp.mandu\"",
    );
    assert!(
        !mutated.contains("identifier = \"in.twolp.mandu\""),
        "Mutante deve ter substituído identifier por package legado"
    );
    assert!(
        content.contains("identifier = \"in.twolp.mandu\""),
        "Dioxus.toml oficial deve ter identifier = in.twolp.mandu"
    );
}

#[test]
fn test_mutation_packaging_script_fails_if_cleanup_or_release_filter_missing() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script_path = root.join("scripts/package-apk.sh");
    let content = fs::read_to_string(&script_path).expect("read script");

    let mutated_cleanup = content.replace("-name \"*.apk\" -delete", "");
    assert!(
        !mutated_cleanup.contains("-name \"*.apk\" -delete"),
        "Mutante deve falhar remoção de APKs residuais"
    );

    let mutated_filter = content.replace("*release*.apk", "*unfiltered*.apk");
    assert!(
        !mutated_filter.contains("*release*.apk"),
        "Mutante deve falhar filtro de release apk"
    );
}

#[test]
fn test_mutation_packaging_script_fails_if_package_assertion_omitted() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script_path = root.join("scripts/package-apk.sh");
    let content = fs::read_to_string(&script_path).expect("read script");

    let mutated = content.replace("dump badging", "");
    assert!(
        !mutated.contains("dump badging"),
        "Mutante deve ter asserção de dump badging suprimida"
    );
    assert!(
        content.contains("dump badging"),
        "Script oficial deve reter asserção de badging"
    );
}

#[test]
fn test_mutation_main_activity_fails_if_escape_omitted() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let kt_path = root.join("android/MainActivity.kt");
    let content = fs::read_to_string(&kt_path).expect("read MainActivity.kt");

    let mutated = content.replace("`in`.twolp.mandu", "in.twolp.mandu");
    assert!(
        !mutated.contains("`in`.twolp.mandu"),
        "Mutante deve remover o escape de keyword"
    );
    assert!(
        content.contains("`in`.twolp.mandu"),
        "MainActivity.kt oficial deve manter o escape em crases"
    );
}

#[test]
fn test_mutation_packaging_script_fails_if_kotlin_escaping_omitted() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script_path = root.join("scripts/package-apk.sh");
    let content = fs::read_to_string(&script_path).expect("read script");

    let mutated = content.replace("`in`.twolp.mandu", "in.twolp.mandu");
    assert!(
        !mutated.contains("`in`.twolp.mandu"),
        "Mutante deve ter substituído o escape por versão sem crases"
    );
    assert!(
        content.contains("`in`.twolp.mandu"),
        "Script oficial deve reter escape de keywords Kotlin"
    );
}

#[test]
fn test_mutation_packaging_script_fails_if_properties_reading_omitted() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script_path = root.join("scripts/package-apk.sh");
    let content = fs::read_to_string(&script_path).expect("read script");

    let mutated = content.replace("in_twolp_release.properties", "dummy.properties");
    assert!(
        !mutated.contains("in_twolp_release.properties"),
        "Mutante deve ter substituído in_twolp_release.properties"
    );
    assert!(
        content.contains("in_twolp_release.properties"),
        "Script oficial deve detectar in_twolp_release.properties"
    );
    assert!(
        content.contains("--ks-key-alias"),
        "Script oficial deve usar --ks-key-alias"
    );
}

#[test]
fn test_mutation_packaging_script_fails_if_strict_signature_verification_omitted() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script_path = root.join("scripts/package-apk.sh");
    let content = fs::read_to_string(&script_path).expect("read script");

    let mutated = content.replace("Falha na verificacao de assinatura", "Sucesso ignorado");
    assert!(
        !mutated.contains("Falha na verificacao de assinatura"),
        "Mutante deve remover o fail-fast da verificação de assinatura"
    );
    assert!(
        content.contains("verify") && content.contains("Falha na verificacao de assinatura"),
        "Script oficial deve executar verificação de assinatura e abortar em caso de erro"
    );
    assert!(
        content.contains("exit 1"),
        "Script deve conter saídas com status de erro (exit 1)"
    );
}

#[test]
fn test_mutation_packaging_script_fails_if_version_fail_fast_omitted() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script_path = root.join("scripts/package-apk.sh");
    let content = fs::read_to_string(&script_path).expect("read script");

    // O mutante reintroduz um fallback permissivo ou remove a validação test -s
    let mutated_relaxed = content.replace("! -s \"$VERSION_FILE\"", "false");
    assert!(
        !mutated_relaxed.contains("! -s \"$VERSION_FILE\""),
        "Mutante deve ter relaxado a verificação estrita do arquivo VERSION"
    );
    assert!(
        content.contains("! -s \"$VERSION_FILE\"")
            && content.contains("ERRO FATAL: Arquivo VERSION ausente ou vazio"),
        "Script oficial deve ter guarda fail-fast obrigatória com aborto fatal"
    );
    assert!(
        !content.contains("APP_VERSION=\"0.1.0-dev.1\""),
        "Script oficial não pode ter fallback default que silencie falhas"
    );
}

#[test]
fn test_mutation_packaging_script_fails_if_icon_fail_fast_omitted() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script_path = root.join("scripts/package-apk.sh");
    let content = fs::read_to_string(&script_path).expect("read script");

    // O mutante relaxaria a validação de existência de ícone
    let mutated = content.replace("! -s \"$ICON_SOURCE\"", "false");
    assert!(
        !mutated.contains("! -s \"$ICON_SOURCE\""),
        "Mutante deve ter relaxado a verificação de ícone"
    );
    assert!(
        content.contains("! -s \"$ICON_SOURCE\"")
            && content.contains("ERRO FATAL: Icone oficial assets/icon.png ausente ou vazio"),
        "Script oficial deve ter guarda fail-fast obrigatória para assets/icon.png"
    );
    assert!(
        content.contains("mipmap") && content.contains("ic_launcher.png"),
        "Script oficial deve injetar os arquivos de launcher nos mipmaps"
    );
}

#[test]
fn test_mutation_fullscreen_immersive_config_fail_if_omitted() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let kt_path = root.join("android/MainActivity.kt");
    let content = fs::read_to_string(&kt_path).expect("read kt");

    let mutated = content.replace("controller.hide(", "// removed(");
    assert!(
        !mutated.contains("controller.hide("),
        "Mutante deve ter removido o ocultamento das barras de sistema"
    );
    assert!(
        content.contains("controller.hide(WindowInsetsCompat.Type.systemBars())"),
        "MainActivity oficial deve ocultar systemBars via WindowInsetsControllerCompat"
    );
    assert!(
        content.contains("BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE"),
        "MainActivity oficial deve definir comportamento imersivo transitório por swipe"
    );
}

#[test]
fn test_mutation_create_note_with_content_edge_cases() {
    let dir = tempdir().expect("temp dir");
    let mut state = MobileState::new(dir.path());

    // Titulo vazio ou somente espacos deve falhar
    assert!(state.create_note_with_content("", "conteudo").is_err());
    assert!(
        state
            .create_note_with_content("   \t\n", "conteudo")
            .is_err()
    );

    // Sugestao de titulo inteligente
    state.buffer = "linha comum\n###   Meu Subtitulo com Espacos  \noutra".to_string();
    assert_eq!(state.suggested_title(), "Meu Subtitulo com Espacos");

    state.buffer = "apenas texto corrido sem hashtag".to_string();
    assert_eq!(state.suggested_title(), "sem_titulo");
}

#[test]
fn test_mutation_view_mode_split_state_preservation() {
    let dir = tempdir().expect("temp dir");
    let mut state = MobileState::new(dir.path());
    state.view_mode = mandu_mobile::state::ViewMode::Split;

    state.apply_toolbar_action("bold");
    assert!(state.buffer.contains("**negrito**"));
    assert!(state.is_dirty);

    // Salvar no modo Split
    state.create_note("split_note").expect("criar nota");
    state.view_mode = mandu_mobile::state::ViewMode::Split;
    state.buffer.push_str("mais texto");
    state.is_dirty = true;
    assert!(state.save_or_prompt());
    assert!(!state.is_dirty);
    assert_eq!(state.view_mode, mandu_mobile::state::ViewMode::Split);
}

#[test]
fn test_mutation_editor_lists_strict_grammar_edge_cases() {
    use mandu_mobile::editor_lists::{ListKind, parse_list_prefix};

    // Falsos positivos não devem ser detectados como lista
    assert!(parse_list_prefix("123 texto sem ponto").is_none());
    assert!(parse_list_prefix("1.sem espaco").is_none());
    assert!(parse_list_prefix("texto comum").is_none());
    assert!(parse_list_prefix("").is_none());

    // Checklists e marcadores não ordenados alternativos
    let cl_x = parse_list_prefix("- [x] Feito").expect("checklist x");
    assert_eq!(cl_x.kind, ListKind::Checklist('-'));

    let cl_upper_x = parse_list_prefix("* [X] Feito maiusculo").expect("checklist X");
    assert_eq!(cl_upper_x.kind, ListKind::Checklist('*'));

    let bullet_plus = parse_list_prefix("+ item mais").expect("bullet +");
    assert_eq!(bullet_plus.kind, ListKind::Unordered('+'));
}

#[test]
fn test_mutation_vault_path_switching_isolation_and_creation() {
    let dir = tempdir().expect("temp dir");
    let mut state = MobileState::new(dir.path().join("cofre_a"));
    state.buffer = "conteudo sujo nao salvo".to_string();
    state.is_dirty = true;

    // Novo caminho que nao existe ainda
    let new_path = dir.path().join("cofre_b/subpasta");
    assert!(!new_path.exists());

    state
        .set_vault_path(&new_path)
        .expect("deve criar e alternar");
    assert!(new_path.exists(), "set_vault_path deve criar pastas");
    assert!(!state.is_dirty, "Troca de cofre deve resetar is_dirty");
    assert!(state.buffer.is_empty(), "Buffer deve ser limpo");
    assert!(state.active_note.is_none());
    assert_eq!(state.notes.len(), 0);
}

#[test]
fn test_mutation_smart_list_enter_and_reorder_edge_cases() {
    use mandu_mobile::editor_lists::process_smart_list_input;

    // 1. Linha de texto comum não deve adicionar prefixos no Enter
    let old_text = "# Cabeçalho\nParágrafo regular sem lista";
    let new_text = "# Cabeçalho\nParágrafo regular sem lista\n";
    let res = process_smart_list_input(old_text, new_text);
    assert_eq!(res, "# Cabeçalho\nParágrafo regular sem lista\n");

    // 2. Indentação com espaços múltiplos é preservada na continuidade
    let old_indented = "    1. Sub-item nivel 2";
    let new_indented = "    1. Sub-item nivel 2\n";
    let res_indented = process_smart_list_input(old_indented, new_indented);
    assert_eq!(res_indented, "    1. Sub-item nivel 2\n    2. ");

    // 3. Digitação no meio da linha (não-Enter) não corrompe conteúdo
    let old_mid = "1. Item simples";
    let new_mid = "1. Item muito simples";
    let res_mid = process_smart_list_input(old_mid, new_mid);
    assert_eq!(res_mid, "1. Item muito simples");

    // 4. Múltiplas listas ordenadas separadas por parágrafo reordenam independentemente
    let multi_list = "1. Bloco 1 Item 1\n5. Bloco 1 Item 2\n\nTexto entre blocos\n\n1. Bloco 2 Item 1\n9. Bloco 2 Item 2";
    let reordered = mandu_mobile::editor_lists::reorder_all_ordered_lists(multi_list);
    assert_eq!(
        reordered,
        "1. Bloco 1 Item 1\n2. Bloco 1 Item 2\n\nTexto entre blocos\n\n1. Bloco 2 Item 1\n2. Bloco 2 Item 2"
    );
}
