//! Lightweight architecture guards for the CoreSite modular monolith.
//!
//! These checks use only the standard library. They inspect dependency paths
//! in source files; they are guardrails, not a substitute for review or
//! compiler-enforced module visibility.

use std::{
    fs,
    path::{Path, PathBuf},
};

fn rust_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if !root.exists() {
        return files;
    }
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        let entries = fs::read_dir(&directory)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", directory.display()));
        for entry in entries {
            let entry = entry.expect("directory entry must be readable");
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

fn source_text(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
}

fn assert_no_forbidden_imports(root: &Path, forbidden: &[&str], rule: &str) {
    for file in rust_files(root) {
        let source = source_text(&file);
        for forbidden_path in forbidden {
            assert!(
                !source.contains(forbidden_path),
                "{rule}: {} contains forbidden dependency {forbidden_path}",
                file.display()
            );
        }
    }
}

fn src_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src")
}

#[test]
fn domain_layer_does_not_depend_on_frameworks_or_outer_layers() {
    let forbidden = [
        "axum::",
        "tokio::",
        "sqlx::",
        "reqwest::",
        "hyper::",
        "crate::infrastructure",
        "crate::interface",
        "crate::application",
    ];
    assert_no_forbidden_imports(
        &src_root().join("domains"),
        &forbidden,
        "Domain Layer must remain framework- and outer-layer-independent",
    );
}

#[test]
fn application_layer_does_not_depend_on_transport_or_concrete_adapters() {
    let forbidden = [
        "axum::",
        "sqlx::",
        "reqwest::",
        "hyper::",
        "crate::infrastructure",
        "crate::interface",
    ];
    assert_no_forbidden_imports(
        &src_root().join("application"),
        &forbidden,
        "Application Layer must depend on ports, not concrete adapters",
    );
}

#[test]
fn interface_layer_does_not_access_persistence_implementations() {
    let forbidden = ["sqlx::", "reqwest::", "crate::infrastructure"];
    assert_no_forbidden_imports(
        &src_root().join("interface"),
        &forbidden,
        "Interface Layer must invoke application capabilities",
    );
}

#[test]
fn domain_modules_do_not_import_other_domain_internals_directly() {
    let domains_root = src_root().join("domains");
    for file in rust_files(&domains_root) {
        let relative = file
            .strip_prefix(&domains_root)
            .expect("domain source must be under domains/");
        let components: Vec<_> = relative.components().collect();
        let Some(owner_component) = components.first() else {
            continue;
        };
        let owner = owner_component.as_os_str().to_string_lossy();
        let source = source_text(&file);

        for target in [
            "organizations",
            "malls",
            "tenants",
            "leasing",
            "stores",
            "catalog",
            "inventory",
            "pricing",
            "pos",
            "sales",
            "refunds",
            "settlements",
            "customers",
            "subscriptions",
            "reporting",
        ] {
            if target == owner {
                continue;
            }
            let direct_internal = format!("crate::domains::{target}::");
            assert!(
                !source.contains(&direct_internal),
                "{} imports {direct_internal} directly; use an explicit provider-owned application contract",
                file.display()
            );
        }
    }
}
