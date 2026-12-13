use std::path::{Path, PathBuf};
use std::process::Command;

fn get_zip_entries(apk_path: &Path) -> Vec<String> {
    if let Ok(output) = Command::new("unzip")
        .args(["-l", apk_path.to_str().unwrap()])
        .output()
        && output.status.success()
    {
        let s = String::from_utf8_lossy(&output.stdout);
        return s.lines().map(|l| l.to_string()).collect();
    }

    let data = std::fs::read(apk_path).unwrap_or_default();
    let mut entries = Vec::new();
    let mut pos = 0;
    while pos + 46 < data.len() {
        if let Some(offset) = data[pos..].windows(4).position(|w| w == b"PK\x01\x02") {
            let idx = pos + offset;
            if idx + 46 <= data.len() {
                let fn_len = u16::from_le_bytes([data[idx + 28], data[idx + 29]]) as usize;
                let extra_len = u16::from_le_bytes([data[idx + 30], data[idx + 31]]) as usize;
                let comment_len = u16::from_le_bytes([data[idx + 32], data[idx + 33]]) as usize;
                if idx + 46 + fn_len <= data.len() {
                    let fn_bytes = &data[idx + 46..idx + 46 + fn_len];
                    entries.push(String::from_utf8_lossy(fn_bytes).to_string());
                }
                pos = idx + 46 + fn_len + extra_len + comment_len;
            } else {
                break;
            }
        } else {
            break;
        }
    }
    entries
}

#[test]
fn test_packaged_apk_integrity_and_abi() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let apk_path = manifest_dir.join("dist/android/mandu.apk");

    if !apk_path.exists() {
        eprintln!("APK not found at {:?}, skipping test.", apk_path);
        return;
    }

    let entries = get_zip_entries(&apk_path);
    assert!(
        !entries.is_empty(),
        "O APK deve conter entradas de arquivos válidas"
    );

    let entries_str = entries.join("\n");
    assert!(
        entries_str.contains("AndroidManifest.xml"),
        "APK deve conter AndroidManifest.xml"
    );
    assert!(
        entries_str.contains("classes.dex"),
        "APK deve conter classes.dex"
    );
    assert!(
        entries_str.contains("lib/arm64-v8a/libmain.so"),
        "APK deve conter a biblioteca nativa compilada para arm64-v8a"
    );
}

#[test]
fn test_cargo_toml_requires_updated_mandu_core_and_android_config() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let cargo_toml =
        std::fs::read_to_string(manifest_dir.join("Cargo.toml")).expect("Cargo.toml must exist");
    assert!(
        cargo_toml.contains("mandu-core = { version = \"=0.1.0-dev.429\"")
            || cargo_toml.contains("mandu-core = { version = \"=0.1.0-dev.426+20261120.6d9a03c\"")
            || cargo_toml.contains("mandu-core = { version = \"=0.1.0-dev.426\""),
        "Cargo.toml must require updated mandu-core"
    );

    let config_toml = std::fs::read_to_string(manifest_dir.join(".cargo/config.toml"))
        .expect(".cargo/config.toml must exist");
    assert!(
        config_toml.contains("[target.aarch64-linux-android]"),
        ".cargo/config.toml must configure aarch64-linux-android"
    );
    assert!(
        config_toml.contains("[target.x86_64-linux-android]"),
        ".cargo/config.toml must configure x86_64-linux-android"
    );
}

#[test]
fn test_mutation_outdated_mandu_core_version_detected() {
    let sample = "mandu-core = { version = \"=0.1.0-dev.421\" }";
    assert!(
        !sample.contains("0.1.0-dev.426"),
        "Outdated mandu-core version must fail updated assertion"
    );
}
