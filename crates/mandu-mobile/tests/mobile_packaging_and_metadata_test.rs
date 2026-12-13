use std::fs;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn test_fastlane_metadata_structure_and_parity() {
    let root = repo_root();
    let meta_dir = root.join("fastlane/metadata/android/in.twolp.mandu");

    let pt_title = meta_dir.join("pt-BR/title.txt");
    let pt_short = meta_dir.join("pt-BR/short_description.txt");
    let pt_full = meta_dir.join("pt-BR/full_description.txt");

    let en_title = meta_dir.join("en-US/title.txt");
    let en_short = meta_dir.join("en-US/short_description.txt");
    let en_full = meta_dir.join("en-US/full_description.txt");

    let icon = meta_dir.join("icon.png");

    assert!(
        pt_title.exists(),
        "pt-BR/title.txt deve existir em {meta_dir:?}"
    );
    assert!(
        pt_short.exists(),
        "pt-BR/short_description.txt deve existir"
    );
    assert!(pt_full.exists(), "pt-BR/full_description.txt deve existir");

    assert!(en_title.exists(), "en-US/title.txt deve existir");
    assert!(
        en_short.exists(),
        "en-US/short_description.txt deve existir"
    );
    assert!(en_full.exists(), "en-US/full_description.txt deve existir");

    assert!(icon.exists(), "icon.png deve existir em {meta_dir:?}");

    let title_content = fs::read_to_string(&pt_title).expect("ler pt title");
    assert!(title_content.trim() == "Mandu", "Título deve ser 'Mandu'");

    let short_content = fs::read_to_string(&pt_short).expect("ler pt short");
    assert!(
        !short_content.trim().is_empty(),
        "Short description não pode ser vazia"
    );

    let full_content = fs::read_to_string(&pt_full).expect("ler pt full");
    assert!(
        full_content.contains("Mandu"),
        "Full description deve citar Mandu"
    );
}

#[test]
fn test_mandu_mobile_crate_manifests_and_standalone() {
    let root = repo_root();
    let mobile_cargo_path = root.join("Cargo.toml");
    assert!(
        mobile_cargo_path.exists(),
        "Cargo.toml deve existir na raiz do mandu-mobile"
    );
    let mobile_cargo = fs::read_to_string(&mobile_cargo_path).expect("ler mobile Cargo.toml");
    assert!(mobile_cargo.contains("name = \"mandu-mobile\""));
    assert!(mobile_cargo.contains("version = \"0.7\""));

    let dioxus_toml_path = root.join("Dioxus.toml");
    assert!(
        dioxus_toml_path.exists(),
        "Dioxus.toml deve existir na raiz do mandu-mobile"
    );
    let dioxus_toml = fs::read_to_string(&dioxus_toml_path).expect("ler Dioxus.toml");
    assert!(
        dioxus_toml.contains("identifier = \"in.twolp.mandu\""),
        "Dioxus.toml deve declarar identifier = 'in.twolp.mandu' conforme schema 0.7"
    );
}

#[test]
fn test_package_apk_script_exists_and_executable() {
    let root = repo_root();
    let script_path = root.join("scripts/package-apk.sh");
    assert!(script_path.exists(), "scripts/package-apk.sh deve existir");

    let script_content = fs::read_to_string(&script_path).expect("ler script");
    assert!(
        script_content.contains("in.twolp.mandu"),
        "Script deve conter o pacote in.twolp.mandu"
    );
    assert!(
        script_content.contains("--sync-pratilera"),
        "Script deve suportar --sync-pratilera"
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = fs::metadata(&script_path).expect("metadata").permissions();
        assert!(
            perms.mode() & 0o111 != 0,
            "scripts/package-apk.sh deve ser executável"
        );
    }
}

#[test]
fn test_mobile_package_name_and_standalone() {
    assert_eq!(env!("CARGO_PKG_NAME"), "mandu-mobile");
}

#[test]
fn test_package_name_helper() {
    assert_eq!(mandu_mobile::package_name(), "mandu-mobile");
}

#[test]
fn test_package_apk_script_standalone_root_resolution() {
    let root = repo_root();
    let script_path = root.join("scripts/package-apk.sh");
    let script_content = fs::read_to_string(&script_path).expect("ler script");

    assert!(
        script_content.contains("crates/mandu-mobile")
            && script_content.contains("REPO_ROOT=\"$CRATE_DIR\""),
        "Script deve resolver a raiz do workspace no monorepo e cair para o crate no standalone"
    );
}

#[test]
fn test_forgejo_workflow_container_credentials() {
    // Monorepo (mandu#72/#76): o CI do mobile e o workflow por caminho
    // na raiz do workspace, dois niveis acima do crate.
    let root = repo_root();
    let ci_path = root.join("../../.forgejo/workflows/crate-mandu-mobile.yml");
    let ci_content = fs::read_to_string(&ci_path).expect("ler crate-mandu-mobile.yml");

    assert!(
        ci_content.contains("crates/mandu-mobile/**"),
        "workflow deve filtrar por caminho do crate"
    );
    assert!(
        ci_content.contains("secrets.GAMBI_2LP_IN_TOKEN"),
        "workflow deve usar GAMBI_2LP_IN_TOKEN para autenticar o registro"
    );
}

#[test]
fn test_package_apk_multi_architecture_targets() {
    let root = repo_root();
    let script_path = root.join("scripts/package-apk.sh");
    let script_content = fs::read_to_string(&script_path).expect("ler script");

    assert!(
        script_content.contains("aarch64-linux-android"),
        "Script deve compilar para arquitetura aarch64-linux-android por padrão"
    );
    assert!(
        script_content.contains("COMPILE_X86_64") || script_content.contains("BUILD_ALL_ARCHS"),
        "Script deve tornar o alvo x86_64 condicional para poupar o runner de CI"
    );
}

#[test]
fn test_package_apk_script_uses_ssd_cache_and_aarch64_default() {
    let root = repo_root();
    let script_path = root.join("scripts/package-apk.sh");
    let script_content = fs::read_to_string(&script_path).expect("ler script");

    assert!(
        script_content.contains("/var/cache/sccache"),
        "Script deve priorizar cache no SSD em /var/cache/sccache"
    );
    assert!(
        !script_content.contains("/media/hd2/forgejo-cache/sccache"),
        "Script não deve referenciar caminhos legados no disco mecânico /media/hd2"
    );
}

#[test]
fn test_package_apk_application_id_and_legacy_packaging() {
    let root = repo_root();
    let script_path = root.join("scripts/package-apk.sh");
    let script_content = fs::read_to_string(&script_path).expect("ler script");

    assert!(
        script_content.contains("applicationId = \\\"in.twolp.mandu\\\"")
            || script_content.contains("applicationId = \"in.twolp.mandu\""),
        "Script deve injetar applicationId = in.twolp.mandu"
    );
    assert!(
        script_content.contains("useLegacyPackaging = true"),
        "Script deve habilitar useLegacyPackaging para carregar bibliotecas nativas"
    );
}

#[test]
fn test_package_apk_manifest_and_all_gradle_files_update() {
    let root = repo_root();
    let script_path = root.join("scripts/package-apk.sh");
    let script_content = fs::read_to_string(&script_path).expect("ler script");

    assert!(
        script_content.contains("namespace = \\\"in.twolp.mandu\\\"")
            || script_content.contains("namespace = \"in.twolp.mandu\""),
        "Script deve configurar namespace = in.twolp.mandu"
    );
    assert!(
        script_content.contains("AndroidManifest.xml"),
        "Script deve inspecionar e atualizar AndroidManifest.xml"
    );
}

#[test]
fn test_package_apk_release_artifact_selection_and_cleanup() {
    let root = repo_root();
    let script_path = root.join("scripts/package-apk.sh");
    let script_content = fs::read_to_string(&script_path).expect("ler script");

    assert!(
        script_content.contains("-name \"*.apk\" -delete"),
        "Script deve remover APKs residuais em target antes de montar release"
    );
    assert!(
        script_content.contains("*release*.apk"),
        "Script deve priorizar o APK de release gerado"
    );
    assert!(
        script_content.contains("in.twolp.mandu") && script_content.contains("dump badging"),
        "Script deve validar o package name no APK final via aapt dump badging"
    );
}

#[test]
fn test_kotlin_canonical_main_activity_and_escaping() {
    let root = repo_root();
    let kt_path = root.join("android/MainActivity.kt");
    assert!(
        kt_path.exists(),
        "android/MainActivity.kt canônico deve existir"
    );

    let content = fs::read_to_string(&kt_path).expect("ler MainActivity.kt");
    assert!(
        content.contains("`in`.twolp.mandu.BuildConfig"),
        "MainActivity.kt deve conter o escape da palavra reservada Kotlin `in`"
    );

    let dioxus_toml = fs::read_to_string(root.join("Dioxus.toml")).expect("ler Dioxus.toml");
    assert!(
        dioxus_toml.contains("android_main_activity = \"android/MainActivity.kt\""),
        "Dioxus.toml deve apontar para o MainActivity.kt canônico"
    );
}

#[test]
fn test_package_apk_script_escapes_kotlin_keywords() {
    let root = repo_root();
    let script_path = root.join("scripts/package-apk.sh");
    let script_content = fs::read_to_string(&script_path).expect("ler script");

    assert!(
        script_content.contains("`in`.twolp.mandu"),
        "Script deve escapar a palavra reservada `in` nos arquivos Kotlin"
    );
}

#[test]
fn test_package_apk_script_keystore_properties_and_strict_verification() {
    let root = repo_root();
    let script_path = root.join("scripts/package-apk.sh");
    let script_content = fs::read_to_string(&script_path).expect("ler script");

    assert!(
        script_content.contains("in_twolp_release.properties"),
        "Script deve detectar in_twolp_release.properties"
    );
    assert!(
        script_content.contains("storePassword") && script_content.contains("keyAlias"),
        "Script deve extrair storePassword e keyAlias do arquivo de propriedades"
    );
    assert!(
        script_content.contains("--ks-key-alias"),
        "Script deve fornecer --ks-key-alias ao apksigner sign"
    );
    assert!(
        script_content.contains("--key-pass"),
        "Script deve fornecer --key-pass ao apksigner sign"
    );
    assert!(
        script_content.contains("Falha na verificação de assinatura")
            || script_content.contains("ERRO: Falha na verificacao de assinatura"),
        "Script deve emitir erro descritivo e falhar caso apksigner verify rejeite o APK"
    );
}

#[test]
fn test_package_apk_script_strict_version_resolution_fail_fast() {
    let root = repo_root();
    let script_path = root.join("scripts/package-apk.sh");
    let script_content = fs::read_to_string(&script_path).expect("ler script");

    // Proibir terminantemente fallbacks tolerantes / silenciosos
    assert!(
        !script_content.contains("APP_VERSION=\"0.1.0-dev.1\""),
        "Script não pode ter fallback silencioso hardcoded para APP_VERSION"
    );

    // Exigir verificação estrita de existência do arquivo VERSION com erro fatal
    assert!(
        script_content.contains("VERSION_FILE") || script_content.contains("REPO_ROOT/VERSION"),
        "Script deve referenciar o arquivo canônico VERSION"
    );
    assert!(
        script_content.contains("Arquivo VERSION ausente ou vazio")
            || script_content.contains("VERSION ausente")
            || script_content.contains("VERSION nao encontrado"),
        "Script deve emitir erro fatal caso VERSION esteja ausente ou vazio"
    );
}

#[test]
fn test_dioxus_toml_configures_official_icons() {
    let root = repo_root();
    let dioxus_toml_path = root.join("Dioxus.toml");
    let dioxus_toml = fs::read_to_string(&dioxus_toml_path).expect("ler Dioxus.toml");

    assert!(
        dioxus_toml.contains("icon = [\"assets/icon.png\"]")
            || dioxus_toml.contains("icon = [ \"assets/icon.png\" ]"),
        "Dioxus.toml deve configurar explicitamente icon = [\"assets/icon.png\"]"
    );
}

#[test]
fn test_package_apk_script_injects_android_launcher_icons() {
    let root = repo_root();
    let script_path = root.join("scripts/package-apk.sh");
    let script_content = fs::read_to_string(&script_path).expect("ler script");

    assert!(
        script_content.contains("ic_launcher.png") && script_content.contains("res/mipmap"),
        "scripts/package-apk.sh deve injetar o icone oficial nos mipmaps do Android"
    );
    assert!(
        script_content.contains("ic_launcher*.webp")
            && script_content.contains("mipmap-anydpi-v26"),
        "scripts/package-apk.sh deve remover webp conflitantes e adaptive icons legados do robô Android"
    );
}

#[test]
fn test_app_header_renders_official_brand_icon() {
    let root = repo_root();
    let app_rs = fs::read_to_string(root.join("src/app.rs")).expect("ler src/app.rs");
    let assets_rs = fs::read_to_string(root.join("src/assets.rs")).unwrap_or_default();
    let combined = format!("{app_rs}\n{assets_rs}");

    assert!(
        app_rs.contains("MANDU_ICON_DATA_URI"),
        "src/app.rs deve conter a constante MANDU_ICON_DATA_URI com o asset oficial embutido"
    );
    assert!(
        combined.contains("data:image/png;base64,"),
        "deve embutir o ícone via Data URI Base64 para exibição hermética no Android WebView"
    );

    // O ícone deve estar posicionado na ponta direita do header (após a visualização de modos), não no bloco esquerdo
    let right_header_idx = app_rs
        .find("state.write().view_mode = ViewMode::Preview")
        .expect("botão de preview no cabeçalho direito");
    let icon_idx = app_rs
        .rfind("MANDU_ICON_DATA_URI")
        .expect("referência ao ícone");
    assert!(
        icon_idx > right_header_idx,
        "O ícone deve estar localizado na extremidade direita do cabeçalho superior"
    );
}

#[test]
fn test_main_activity_configures_immersive_fullscreen() {
    let root = repo_root();
    let kt_path = root.join("android/MainActivity.kt");
    let kt_content = fs::read_to_string(&kt_path).expect("ler MainActivity.kt");

    assert!(
        kt_content.contains("WindowCompat.setDecorFitsSystemWindows")
            && kt_content.contains("WindowInsetsControllerCompat")
            && kt_content.contains("systemBars"),
        "MainActivity.kt deve configurar tela cheia imersiva com WindowInsetsControllerCompat"
    );
}

#[test]
fn test_app_root_viewport_dvh_and_fullscreen_style() {
    let root = repo_root();
    let app_rs = fs::read_to_string(root.join("src/app.rs")).expect("ler src/app.rs");

    assert!(
        app_rs.contains("100dvh") && app_rs.contains("inset: 0"),
        "src/app.rs deve configurar viewport imersiva com 100dvh e inset: 0"
    );
}

#[test]
fn test_package_apk_script_enables_sccache_dynamically() {
    let root = repo_root();
    let script_path = root.join("scripts/package-apk.sh");
    let script_content = fs::read_to_string(&script_path).expect("ler script");

    assert!(
        script_content.contains("command -v sccache") && script_content.contains("RUSTC_WRAPPER"),
        "scripts/package-apk.sh deve detectar e reabilitar sccache dinamicamente"
    );
    assert!(
        !script_content.contains("export RUSTC_WRAPPER=\"\""),
        "scripts/package-apk.sh não deve forçar RUSTC_WRAPPER vazio indiscriminadamente"
    );
}
