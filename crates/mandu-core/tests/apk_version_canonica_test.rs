//! Testes de contrato da versão canônica do APK Android (mandu#105,
//! gost#87). Spec permanente: docs/dev/versao-canonica-apk.md.
//!
//! Vivem no mandu-core (default-member) pelo mesmo motivo do
//! docs_gosplan005_test: são contratos de repositório inteiro, lidos a
//! partir da raiz do workspace, e precisam rodar no `cargo test` da raiz.

use std::fs;
use std::path::PathBuf;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("raiz do workspace deve existir")
}

fn read(path: PathBuf) -> String {
    fs::read_to_string(&path).unwrap_or_else(|_| panic!("ler {}", path.display()))
}

#[test]
fn test_check_apk_version_script_exists_and_executable() {
    let root = workspace_root();
    let check_path = root.join("crates/mandu-mobile/scripts/check-apk-version.sh");
    assert!(
        check_path.exists(),
        "crates/mandu-mobile/scripts/check-apk-version.sh deve existir (mandu#105)"
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&check_path)
            .expect("metadata do check")
            .permissions()
            .mode();
        assert!(
            mode & 0o111 != 0,
            "check-apk-version.sh deve ser executável"
        );
    }

    let suite_path = root.join("crates/mandu-mobile/tests/test-check-apk-version.sh");
    assert!(
        suite_path.exists(),
        "crates/mandu-mobile/tests/test-check-apk-version.sh deve existir (mandu#105)"
    );
}

#[test]
fn test_package_apk_derives_version_code_from_canonical_version() {
    // versionCode deriva do contador dev do VERSION via
    // check-apk-version.sh; derivação por data é proibida (gost#87).
    let root = workspace_root();
    let script = read(root.join("crates/mandu-mobile/scripts/package-apk.sh"));

    assert!(
        !script.contains("VERSION_CODE=\"$(date"),
        "package-apk.sh não pode derivar versionCode de date (gost#87)"
    );
    assert!(
        script.contains("check-apk-version.sh"),
        "package-apk.sh deve derivar e conferir a versão via check-apk-version.sh"
    );
}

#[test]
fn test_mobile_workflow_runs_apk_version_check_suite() {
    // gost#87 ponto 4: a CI do crate roda a suíte do check, que prova o
    // vermelho de carimbo divergente sem toolchain Android.
    let root = workspace_root();
    let workflow = read(root.join(".forgejo/workflows/crate-mandu-mobile.yml"));

    assert!(
        workflow.contains("test-check-apk-version.sh"),
        "crate-mandu-mobile.yml deve rodar tests/test-check-apk-version.sh"
    );
}
