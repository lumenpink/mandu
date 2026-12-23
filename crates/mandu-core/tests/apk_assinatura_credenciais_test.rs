//! Testes de contrato das credenciais de assinatura do APK (mandu#116).
//! Spec permanente: docs/dev/empacotamento-android.md.
//!
//! Vivem no mandu-core (default-member) pelo mesmo motivo do
//! apk_version_canonica_test: são contratos de repositório inteiro,
//! lidos a partir da raiz do workspace, e precisam rodar no
//! `cargo test` da raiz. A prova comportamental (fail-fast sem
//! credencial, assinatura com ambiente e com propriedades) vive na
//! suíte bash test-package-apk-credentials.sh; aqui ficam as
//! asserções estruturais sobre os dois empacotadores.
//!
//! Nenhum valor de segredo nestes testes: as asserções de ausência
//! procuram o idioma de preenchimento com literal, nunca o valor.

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

/// Verdadeiro se `content` preenche `var` com um literal embutido no
/// idioma `[ -z "$VAR" ] && VAR="..."` — isto é, o caractere após a
/// aspa de abertura não é `$` (expansão de variável/comando).
fn fills_with_literal(content: &str, var: &str) -> bool {
    let needle = format!("&& {var}=\"");
    let mut rest = content;
    while let Some(pos) = rest.find(&needle) {
        let after = &rest[pos + needle.len()..];
        match after.chars().next() {
            Some('$') | None => {}
            Some(_) => return true,
        }
        rest = &rest[pos + needle.len()..];
    }
    false
}

/// Verdadeiro se algum `--ks-pass "pass:..."` do script traz literal
/// em vez de expansão de variável.
fn ks_pass_with_literal(content: &str) -> bool {
    let needle = "--ks-pass \"pass:";
    let mut rest = content;
    while let Some(pos) = rest.find(needle) {
        let after = &rest[pos + needle.len()..];
        match after.chars().next() {
            Some('$') | None => {}
            Some(_) => return true,
        }
        rest = &rest[pos + needle.len()..];
    }
    false
}

#[test]
fn test_credentials_suite_exists_and_executable() {
    let root = workspace_root();
    let suite_path = root.join("crates/mandu-mobile/tests/test-package-apk-credentials.sh");
    assert!(
        suite_path.exists(),
        "crates/mandu-mobile/tests/test-package-apk-credentials.sh deve existir (mandu#116)"
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&suite_path)
            .expect("metadata da suíte")
            .permissions()
            .mode();
        assert!(
            mode & 0o111 != 0,
            "test-package-apk-credentials.sh deve ser executável"
        );
    }
}

#[test]
fn test_canonical_packager_fails_fast_without_credentials() {
    let root = workspace_root();
    let script = read(root.join("crates/mandu-mobile/scripts/package-apk.sh"));

    assert!(
        script.contains("ERR_KEYSTORE_CREDENCIAIS_AUSENTES"),
        "package-apk.sh canônico deve abortar com ERR_KEYSTORE_CREDENCIAIS_AUSENTES sem credencial (mandu#116)"
    );
    for var in ["STORE_PASS", "KEY_ALIAS", "KEY_PASS"] {
        assert!(
            !fills_with_literal(&script, var),
            "package-apk.sh canônico não pode preencher {var} com valor-padrão embutido (mandu#116)"
        );
    }
    assert!(
        !script.contains("KEY_PASS=\"$STORE_PASS\""),
        "package-apk.sh canônico não pode derivar a senha da chave da senha da store (mandu#116)"
    );
}

#[test]
fn test_root_packager_resolves_credentials_and_fails_fast() {
    let root = workspace_root();
    let script = read(root.join("scripts/package-apk.sh"));

    assert!(
        script.contains("ERR_KEYSTORE_CREDENCIAIS_AUSENTES"),
        "scripts/package-apk.sh deve abortar com ERR_KEYSTORE_CREDENCIAIS_AUSENTES sem credencial (mandu#116)"
    );
    assert!(
        script.contains("in_twolp_release.properties"),
        "scripts/package-apk.sh deve detectar in_twolp_release.properties (mandu#116)"
    );
    assert!(
        script.contains("storePassword") && script.contains("keyAlias"),
        "scripts/package-apk.sh deve extrair storePassword e keyAlias do arquivo de propriedades (mandu#116)"
    );
    assert!(
        script.contains("--ks-key-alias") && script.contains("--key-pass"),
        "scripts/package-apk.sh deve fornecer --ks-key-alias e --key-pass ao apksigner sign (mandu#116)"
    );
    assert!(
        !ks_pass_with_literal(&script),
        "scripts/package-apk.sh não pode passar senha literal ao apksigner (mandu#116)"
    );
}
