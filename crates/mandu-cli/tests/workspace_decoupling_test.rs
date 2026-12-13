use std::fs;
use std::path::PathBuf;

/// Extrai o conteúdo de uma lista `chave = [ ... ]` do Cargo.toml raiz.
fn lista<'a>(content: &'a str, chave: &str) -> &'a str {
    let inicio = content
        .find(&format!("{chave} = ["))
        .unwrap_or_else(|| panic!("Cargo.toml raiz sem {chave}"));
    let resto = &content[inicio..];
    let fim = resto.find(']').expect("lista fechada no Cargo.toml raiz");
    &resto[..fim]
}

#[test]
fn test_workspace_reunificado_default_members_leves() {
    // Reunificação (mandu#72, decisão da Lumen em 2026-12-13): os crates que
    // viviam em repos separados voltaram ao workspace com histórico
    // preservado. O invariante do desacoplamento antigo (spec 39) muda de
    // lugar: o que protege o tempo de compilação agora é o default-members,
    // que continua sendo só core, cli e tui.
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root_cargo_toml = manifest_dir
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("Cargo.toml");
    let content = fs::read_to_string(&root_cargo_toml).expect("Ler Cargo.toml raiz");

    let members = lista(&content, "members");
    for crate_path in [
        "crates/mandu-core",
        "crates/mandu-cli",
        "crates/mandu-tui",
        "crates/mandu-mobile",
        "crates/mandu-gui",
        "crates/mandu-server",
        "crates/mandu-web",
    ] {
        assert!(
            members.contains(&format!("\"{crate_path}\"")),
            "members sem {crate_path}"
        );
    }

    let default_members = lista(&content, "default-members");
    for crate_path in ["crates/mandu-core", "crates/mandu-cli", "crates/mandu-tui"] {
        assert!(
            default_members.contains(&format!("\"{crate_path}\"")),
            "default-members sem {crate_path}"
        );
    }
    for crate_path in [
        "crates/mandu-mobile",
        "crates/mandu-gui",
        "crates/mandu-server",
        "crates/mandu-web",
    ] {
        assert!(
            !default_members.contains(&format!("\"{crate_path}\"")),
            "default-members não deve conter o crate pesado {crate_path}"
        );
    }
}

#[test]
fn test_mutation_rejection_of_heavy_crate_in_default_members() {
    let dummy_mutated_content = r#"
        [workspace]
        members = [
            "crates/mandu-core",
            "crates/mandu-cli",
            "crates/mandu-gui",
        ]
        default-members = [
            "crates/mandu-core",
            "crates/mandu-gui",
        ]
    "#;

    let default_members = lista(dummy_mutated_content, "default-members");
    let has_heavy = default_members.contains("\"crates/mandu-gui\"")
        || default_members.contains("\"crates/mandu-mobile\"")
        || default_members.contains("\"crates/mandu-server\"")
        || default_members.contains("\"crates/mandu-web\"");

    assert!(
        has_heavy,
        "Mutação simulada com mandu-gui em default-members deve ser detectada"
    );
}
