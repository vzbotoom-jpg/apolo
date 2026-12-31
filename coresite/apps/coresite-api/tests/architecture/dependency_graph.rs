use super::support::module_resolver::resolve_crate_modules;
use std::path::Path;
use tempfile::TempDir;

fn create_test_root() -> TempDir {
    tempfile::tempdir().expect("cannot create temporary test directory")
}

fn write_file(root: &Path, relative_path: &str, contents: &str) {
    let path = root.join(relative_path);

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .unwrap_or_else(|error| panic!("cannot create {}: {error}", parent.display()));
    }

    std::fs::write(&path, contents)
        .unwrap_or_else(|error| panic!("cannot write {}: {error}", path.display()));
}

#[test]
fn module_resolver_detects_missing_module_file() {
    let root = create_test_root();
    write_file(root.path(), "lib.rs", "mod missing;");

    let error = resolve_crate_modules(&root.path().join("lib.rs"))
        .expect_err("missing module must be rejected");

    assert!(error.contains("no source file"), "{error}");
}

#[test]
fn module_resolver_detects_missing_nested_module_file() {
    let root = create_test_root();

    write_file(root.path(), "lib.rs", "mod domains;");
    write_file(root.path(), "domains/mod.rs", "pub mod pos;");

    let error = resolve_crate_modules(&root.path().join("lib.rs"))
        .expect_err("missing nested module must be rejected");

    assert!(error.contains("no source file"), "{error}");
}

#[test]
fn module_resolver_detects_ambiguous_module_file() {
    let root = create_test_root();

    write_file(root.path(), "lib.rs", "mod sample;");
    write_file(root.path(), "sample.rs", "");
    write_file(root.path(), "sample/mod.rs", "");

    let error = resolve_crate_modules(&root.path().join("lib.rs"))
        .expect_err("ambiguous module must be rejected");

    assert!(error.contains("ambiguous module"), "{error}");
}

#[test]
fn module_resolver_detects_duplicate_module_source_reference() {
    let root = create_test_root();

    write_file(
        root.path(),
        "lib.rs",
        r#"
            #[path = "shared.rs"]
            mod first;

            #[path = "shared.rs"]
            mod second;
        "#,
    );
    write_file(root.path(), "shared.rs", "");

    let error = resolve_crate_modules(&root.path().join("lib.rs"))
        .expect_err("duplicate source reference must be rejected");

    assert!(error.contains("referenced more than once"), "{error}");
}

#[test]
fn module_resolver_follows_external_modules() {
    let root = create_test_root();

    write_file(root.path(), "lib.rs", "mod domains;");
    write_file(root.path(), "domains/mod.rs", "pub mod pos;");
    write_file(root.path(), "domains/pos.rs", "pub mod model;");
    write_file(root.path(), "domains/pos/model.rs", "");

    let modules =
        resolve_crate_modules(&root.path().join("lib.rs")).expect("external modules must resolve");

    assert_eq!(modules.len(), 1);
    assert!(modules[0].module_path.is_empty());

    let domains = &modules[0].children[0];
    assert_eq!(domains.module_path, vec!["domains"]);

    let pos = &domains.children[0];
    assert_eq!(pos.module_path, vec!["domains", "pos"]);

    let model = &pos.children[0];
    assert_eq!(model.module_path, vec!["domains", "pos", "model"]);
}

#[test]
fn module_resolver_follows_path_attribute() {
    let root = create_test_root();

    write_file(
        root.path(),
        "lib.rs",
        r#"#[path = "custom/module.rs"] mod sample;"#,
    );
    write_file(root.path(), "custom/module.rs", "");

    let modules =
        resolve_crate_modules(&root.path().join("lib.rs")).expect("path attribute must resolve");

    assert_eq!(modules.len(), 1);

    let sample = &modules[0].children[0];

    assert_eq!(sample.module_path, vec!["sample"]);
    assert!(
        sample.source_file.ends_with("custom/module.rs"),
        "unexpected source file: {}",
        sample.source_file.display()
    );
}
