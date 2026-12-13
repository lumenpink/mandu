use std::env;
use std::path::PathBuf;
use std::process::Command;

pub const JOAJU_STATIC_REQUIRED_VERSION: &str = "0.2.0-dev.137+20261109.df2603d";
pub const JOAJU_STATIC_FALLBACK_VERSION: &str = "0.2.0-dev.137";

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let target = env::var("TARGET").unwrap_or_else(|_| "x86_64-unknown-linux-gnu".to_string());
    println!("cargo:rerun-if-changed=build.rs");
    for var in [
        "GAMBI_2LP_IN_TOKEN",
        "GIT_2LP_TOKEN",
        "REGISTRY_TOKEN",
        "LUMEN_REGISTRY_TOKEN",
        "FORGEJO_TOKEN",
        "JOAJU_STATIC_VERSION",
    ] {
        println!("cargo:rerun-if-env-changed={var}");
    }

    // No Android, motores pesados C-ABI (Typst/PDF) sao desativados;
    // a vinculacao da staticlib de Linux causaria conflitos com Bionic libc e libstd.
    if target.contains("android") {
        return;
    }

    // 1. Verificar se existe biblioteca estática local construída no repositório joaju
    let mut local_paths = vec![PathBuf::from(format!(
        "/home/lumen/src/joaju/target/{target}/release"
    ))];
    if target.contains("x86_64-unknown-linux") {
        local_paths.push(PathBuf::from(
            "/home/lumen/src/joaju/target/x86_64-unknown-linux-musl/release",
        ));
        local_paths.push(PathBuf::from("/home/lumen/src/joaju/target/release"));
        local_paths.push(PathBuf::from("/home/lumen/src/joaju/target/debug"));
    }

    let mut found_dir = None;
    for p in &local_paths {
        if p.join("libjoaju.a").exists() || p.join("joaju.lib").exists() {
            found_dir = Some(p.clone());
            break;
        }
    }

    let link_dir = if let Some(dir) = found_dir {
        dir
    } else {
        // 2. Se não existir localmente, baixar o artefato da Forgejo Generic Packages
        let target_artifact = if target.contains("windows") {
            "libjoaju-x86_64-windows.a"
        } else if target.contains("aarch64") {
            "libjoaju-aarch64-linux.a"
        } else {
            "libjoaju-x86_64-linux.a"
        };

        let dest_lib = out_dir.join("libjoaju.a");
        if !dest_lib.exists() {
            let version = env::var("JOAJU_STATIC_VERSION")
                .unwrap_or_else(|_| JOAJU_STATIC_REQUIRED_VERSION.to_string());
            let url = format!(
                "https://gambi.2lp.in/api/packages/lumen/generic/joaju-static/{}/{}",
                version, target_artifact
            );

            let token = env::var("GAMBI_2LP_IN_TOKEN")
                .or_else(|_| env::var("GIT_2LP_TOKEN"))
                .or_else(|_| env::var("REGISTRY_TOKEN"))
                .or_else(|_| env::var("LUMEN_REGISTRY_TOKEN"))
                .or_else(|_| env::var("FORGEJO_TOKEN"))
                .unwrap_or_else(|_| {
                    panic!(
                        "Token de registro ausente: defina GAMBI_2LP_IN_TOKEN \
                         (ou GIT_2LP_TOKEN, REGISTRY_TOKEN, LUMEN_REGISTRY_TOKEN, \
                         FORGEJO_TOKEN) para baixar o artefato estatico do joaju. \
                         Nao ha fallback hardcoded por seguranca (mandu#74)."
                    )
                });
            let token = token.strip_prefix("Bearer ").unwrap_or(&token).to_string();

            let status = Command::new("curl")
                .arg("-s")
                .arg("-f")
                .arg("--http1.1")
                .arg("--retry")
                .arg("3")
                .arg("-H")
                .arg(format!("Authorization: token {}", token))
                .arg("-o")
                .arg(&dest_lib)
                .arg(&url)
                .status();

            if status.is_err() || !status.unwrap().success() || !dest_lib.exists() {
                // Fallback estrito para versao canonica sem metadata se o primario falhar
                let fallback_url = format!(
                    "https://gambi.2lp.in/api/packages/lumen/generic/joaju-static/{}/{}",
                    JOAJU_STATIC_FALLBACK_VERSION, target_artifact
                );
                let fallback_status = Command::new("curl")
                    .arg("-s")
                    .arg("-f")
                    .arg("--http1.1")
                    .arg("--retry")
                    .arg("3")
                    .arg("-H")
                    .arg(format!("Authorization: token {}", token))
                    .arg("-o")
                    .arg(&dest_lib)
                    .arg(&fallback_url)
                    .status();

                if fallback_status.is_err()
                    || !fallback_status.unwrap().success()
                    || !dest_lib.exists()
                {
                    panic!(
                        "Falha ao baixar artefato estático joaju ({}) de {} (e fallback {}). Verifique conectividade e credenciais.",
                        target_artifact, url, JOAJU_STATIC_FALLBACK_VERSION
                    );
                }
            }
        }
        out_dir
    };

    println!("cargo:rustc-link-search=native={}", link_dir.display());
    println!("cargo:rustc-link-lib=static=joaju");
    // Tolerar duplicidade de símbolos entre o runtime Rust contido no libjoaju.a e a libstd
    println!("cargo:rustc-link-arg=-Wl,--allow-multiple-definition");
    println!("cargo:rerun-if-changed=build.rs");
}
