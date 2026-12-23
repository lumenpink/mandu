//! Contrato do espelho de checks no GitHub (ticket #103, onda 2 da CI
//! externa) — ver `docs/ci-e-espelho-github.md`.
//!
//! Trava a equivalência entre os workflows canônicos
//! (`.forgejo/workflows/*.yml`) e o espelho
//! (`.github/workflows/ci.yml`): o espelho contém só os checks de todos
//! os workflows canônicos, na imagem hermética vinda do GHCR, com a
//! guarda de `server_url`, sem segredos e sem nenhum passo de
//! publicação ou deploy.

use std::fs;
use std::path::PathBuf;

/// Raiz do workspace (o teste mora em `crates/mandu-core/tests/`).
fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

const CANONICOS: [&str; 5] = [
    ".forgejo/workflows/ci.yml",
    ".forgejo/workflows/crate-mandu-gui.yml",
    ".forgejo/workflows/crate-mandu-mobile.yml",
    ".forgejo/workflows/crate-mandu-server.yml",
    ".forgejo/workflows/crate-mandu-web.yml",
];

fn espelho() -> String {
    fs::read_to_string(raiz().join(".github/workflows/ci.yml"))
        .expect(".github/workflows/ci.yml deve existir (espelho de checks do ticket #103)")
}

fn canonico(path: &str) -> String {
    fs::read_to_string(raiz().join(path)).unwrap_or_else(|_| panic!("{path} deve existir"))
}

#[test]
fn espelho_usa_imagem_hermetica_do_ghcr() {
    let espelho = espelho();
    assert!(
        espelho.contains("ghcr.io/lumenpink/gost-ci-cross:latest"),
        "espelho deve usar a imagem gost-ci-cross do GHCR"
    );
    assert!(
        !espelho.contains("gambi.2lp.in/lumen/gost-ci-cross"),
        "espelho não deve apontar pro registro local da Gambi"
    );
}

#[test]
fn canonicos_usam_imagem_hermetica_do_ghcr() {
    for path in CANONICOS {
        let canonico = canonico(path);
        assert!(
            canonico.contains("ghcr.io/lumenpink/gost-ci-cross:latest"),
            "{path} deve ler a imagem gost-ci-cross do GHCR"
        );
        assert!(
            !canonico.contains("gambi.2lp.in/lumen/gost-ci-cross"),
            "{path} não deve apontar pro registro local da Gambi"
        );
    }
}

#[test]
fn espelho_tem_guarda_de_server_url_em_todos_os_jobs() {
    let espelho = espelho();
    // Cinco jobs: o principal e os quatro por crate.
    assert_eq!(
        espelho
            .matches("if: github.server_url == 'https://github.com'")
            .count(),
        5,
        "cada job do espelho precisa da guarda contra o fallback da Forgejo"
    );
}

#[test]
fn espelho_registra_safe_directory_pro_git_do_conteiner() {
    let espelho = espelho();
    assert_eq!(
        espelho
            .matches("git config --global --add safe.directory \"$GITHUB_WORKSPACE\"")
            .count(),
        5,
        "cada job em contêiner precisa registrar o safe.directory após o checkout"
    );
}

#[test]
fn espelho_contem_so_os_checks_dos_canonicos() {
    let espelho = espelho();
    for comando in [
        // Job principal (.forgejo/workflows/ci.yml, job test).
        "cargo fmt --check",
        "cargo clippy --all-targets --all-features -- -D warnings",
        "cargo test --all-targets",
        "cargo test -p mandu-core --features storage-mocambo",
        // Jobs por crate (mandu#76).
        "cargo check -p mandu-gui --all-targets",
        "cargo test -p mandu-gui",
        "cargo check -p mandu-mobile --all-targets",
        "cargo test -p mandu-mobile",
        "bash crates/mandu-mobile/tests/test-check-apk-version.sh",
        "bash crates/mandu-mobile/tests/test-package-apk-credentials.sh",
        "cargo check -p mandu-server --all-targets",
        "cargo test -p mandu-server",
        "cargo check -p mandu-web --all-targets",
        "cargo test -p mandu-web",
    ] {
        assert!(espelho.contains(comando), "espelho sem o check: {comando}");
    }
}

#[test]
fn espelho_nao_publica_nem_usa_segredos() {
    let espelho = espelho();
    for proibido in [
        "deploy-banca",
        "deploy-site",
        "wrangler deploy",
        "secrets.",
        "GAMBI_2LP_IN_TOKEN",
        "CLOUDFLARE_API_TOKEN",
    ] {
        assert!(
            !espelho.contains(proibido),
            "espelho não pode conter passo de publicação/CD nem segredo: {proibido}"
        );
    }
    // O CD continua existindo só no workflow canônico.
    let principal = canonico(".forgejo/workflows/ci.yml");
    assert!(
        principal.contains("deploy-banca") && principal.contains("deploy-site"),
        "publish/CD continua no workflow canônico"
    );
}

#[test]
fn espelho_nao_traz_o_par_de_no_proxy_que_o_github_rejeita() {
    let espelho = espelho();
    assert!(
        !(espelho.contains("no_proxy") && espelho.contains("NO_PROXY")),
        "no_proxy e NO_PROXY juntos no mesmo env invalidam o workflow no GitHub"
    );
}
