use mandu_web::{package_name, package_version};

#[test]
fn test_package_identity() {
    assert_eq!(package_name(), "mandu-web");
    assert_eq!(env!("CARGO_PKG_NAME"), "mandu-web");
}

#[test]
fn test_package_version_and_metadata() {
    assert!(!package_version().is_empty());
    assert_eq!(package_version(), env!("CARGO_PKG_VERSION"));
}

#[test]
fn test_package_mutation_resistance() {
    let name = package_name();
    assert_eq!(name.trim(), name);
    assert!(!name.contains(' '));
    assert!(name.starts_with("mandu"));

    let version = package_version();
    assert_eq!(version.trim(), version);
    assert!(version.chars().next().unwrap().is_ascii_digit());
}
