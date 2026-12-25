//! Contrato do espelho de checks no GitHub (ticket #103, onda 2 da CI
//! externa; esteira de publicação do APK acrescentada no ticket #124,
//! decisão da dona de 2026-12-25) — ver `docs/ci-e-espelho-github.md`.
//!
//! Trava a equivalência entre os workflows canônicos
//! (`.forgejo/workflows/*.yml`) e o espelho
//! (`.github/workflows/ci.yml`): o espelho contém os checks de todos
//! os workflows canônicos, na imagem hermética vinda do GHCR, com a
//! guarda de `server_url` — e, desde o #124, a esteira de publicação
//! do APK pelo molde do Lauda (build do APK + pacote genérico +
//! notify OIDC + bump depois da publicação), porque o Actions da
//! Gambi está desligado e o CD dos workflows canônicos não roda. A
//! cláusula da onda 2 ("publicação exclusiva de casa") foi revogada
//! por aquela decisão nos repos mandu e cafofo.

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
    // Oito jobs com a guarda: os cinco de check (o principal e os
    // quatro por crate) e os três da esteira de publicação que rodam
    // git/cccp em contêiner (build-apk, publish, version-bump). O
    // notify não tem checkout nem contêiner e segue o molde do
    // Lauda, sem a guarda.
    assert_eq!(
        espelho
            .matches("if: github.server_url == 'https://github.com'")
            .count(),
        8,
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
        8,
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
    // O nome do teste é histórico (onda 2): o contrato novo (#124) é
    // o do molde do Lauda — o espelho publica o pacote do APK e
    // notifica o Gossnab, mas os CDs legados (deploy-banca/
    // deploy-site dos canônicos, wrangler) e o token de Cloudflare
    // seguem fora do espelho, e o segredo de webhook aposentado
    // pelo OIDC não entra.
    let espelho = espelho();
    for proibido in [
        "deploy-banca",
        "deploy-site",
        "wrangler deploy",
        "CLOUDFLARE_API_TOKEN",
        "GOSSNAB_GITHUB_WEBHOOK_SECRET",
    ] {
        assert!(
            !espelho.contains(proibido),
            "espelho não pode conter CD legado nem segredo aposentado: {proibido}"
        );
    }
    // Os arquivos canônicos seguem existindo com os jobs deles; é o
    // Actions da Gambi desligado que os impede de rodar (registro no
    // doc), não este espelho.
    let principal = canonico(".forgejo/workflows/ci.yml");
    assert!(
        principal.contains("deploy-banca") && principal.contains("deploy-site"),
        "os jobs de CD continuam registrados no workflow canônico"
    );
}

#[test]
fn espelho_tem_a_esteira_de_publicacao_do_apk() {
    // Ticket #124 (decisão da dona de 2026-12-25, molde do Lauda):
    // build do APK pelo script canônico do crate, pacote genérico
    // na forja, notify OIDC e bump depois da publicação — a ordem
    // publish -> bump é a trava da versão fantasma (gossnab#135).
    let espelho = espelho();
    for job in ["build-apk:", "publish:", "notify:", "version-bump:"] {
        assert!(espelho.contains(job), "espelho deve declarar o job {job}");
    }
    assert!(
        espelho.contains("crates/mandu-mobile/scripts/package-apk.sh"),
        "build-apk usa o empacotador canônico do crate (mandu#105)"
    );
    assert!(
        espelho.contains("crates/mandu-mobile/scripts/check-apk-version.sh"),
        "build-apk confere a versão canônica do APK antes de publicar (gost#87)"
    );
    assert!(
        espelho.contains("cccp package upload"),
        "publish sobe o APK pro pacote genérico da forja via cccp"
    );
    assert!(
        espelho.contains("needs: [build-apk]") && espelho.contains("needs: [publish]"),
        "a cadeia é build-apk -> publish -> notify/version-bump"
    );
    assert!(
        espelho.contains("webhooks/github") && espelho.contains("id-token: write"),
        "notify é o ci_ready OIDC do molde (sem segredo compartilhado)"
    );
    // O gatilho de push cobre qualquer branch: é o que dá run pro
    // head da branch curta de bump, cujo veredito o próprio job lê.
    assert!(
        espelho.contains("branches:\n      - '**'"),
        "push em qualquer branch dispara os checks (veredito do bump)"
    );
}

#[test]
fn delivery_toml_declara_a_frente_mobile_do_mandu() {
    let delivery = fs::read_to_string(raiz().join(".gost/delivery.toml"))
        .expect(".gost/delivery.toml deve existir (ticket #124)");
    assert!(
        delivery.contains("in.twolp.mandu") && delivery.contains("pratilera"),
        "delivery.toml declara a frente mobile pra Pratilera com o app_id canônico"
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
