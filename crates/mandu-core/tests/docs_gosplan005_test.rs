//! Guarda da GOSPLAN-005 no Mandu (mandu#94): especificação vive na
//! documentação permanente (`docs/`), nunca em arquivos efêmeros por
//! ticket em `docs/specs/`.

use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest
        .ancestors()
        .nth(2)
        .expect("raiz do repo a partir de crates/mandu-core")
        .to_path_buf()
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("ler {}: {e}", path.display()))
}

#[test]
fn specs_efemeras_nao_existem_mais() {
    let specs = repo_root().join("docs").join("specs");
    assert!(
        !specs.exists(),
        "docs/specs/ voltou a existir — GOSPLAN-005 proíbe specs efêmeras por ticket"
    );
}

#[test]
fn referencias_apontam_para_docs_dev() {
    let root = repo_root();
    let planilha = read(&root.join("crates/mandu-tui/src/planilha.rs"));
    assert!(
        planilha.contains("docs/dev/grade-planilhas-escopo.md"),
        "planilha.rs deve citar o destino vivo da spec da grade em docs/dev/"
    );
    let musl = read(&root.join("tests/test_build_size_and_static_musl.sh"));
    assert!(
        musl.contains("docs/dev/build-musl-estatico.md"),
        "o teste de build musl deve ler a spec no destino vivo em docs/dev/"
    );
    let changelog = read(&root.join("CHANGELOG.md"));
    assert!(
        changelog.contains("docs/dev/gramatica-frontmatter-e-numeracao.md"),
        "CHANGELOG deve citar a gramática de frontmatter no destino vivo em docs/dev/"
    );
}

#[test]
fn documentacao_permanente_migrada_existe() {
    let dev = repo_root().join("docs").join("dev");
    for f in [
        "contrato-vault-scanner-parser.md",
        "contrato-links-grafo-e-fuzzy.md",
        "gramatica-frontmatter-e-numeracao.md",
        "gramatica-numeracao-de-titulos.md",
        "atualizador-banca.md",
        "build-musl-estatico.md",
        "arquitetura-features-do-core.md",
        "casca-de-editores-e-conflito.md",
        "storage-mocambo-webdav.md",
        "regra-crate-ffi-joaju.md",
        "paridade-android-joaju.md",
        "grade-planilhas-escopo.md",
    ] {
        assert!(
            dev.join(f).is_file(),
            "documento permanente ausente: docs/dev/{f}"
        );
    }
}
