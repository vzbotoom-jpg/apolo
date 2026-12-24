//! AST-based architecture guards for the CoreSite modular monolith.
//!
//! These checks validate the expected source layout and inspect parsed Rust
//! syntax. They are guardrails, not a substitute for compiler visibility,
//! dependency-crate boundaries, or architectural review.

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

use syn::{
    Path as SynPath, UseTree,
    visit::{self, Visit},
};

const DOMAINS: &[&str] = &[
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
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Layer {
    Domain,
    Application,
    Infrastructure,
    Interface,
}

impl Layer {
    fn forbidden_prefixes(self) -> &'static [&'static [&'static str]] {
        match self {
            Layer::Domain => &[
                &["axum"],
                &["tokio"],
                &["sqlx"],
                &["reqwest"],
                &["hyper"],
                &["crate", "application"],
                &["crate", "infrastructure"],
                &["crate", "interface"],
            ],
            Layer::Application => &[
                &["axum"],
                &["sqlx"],
                &["reqwest"],
                &["hyper"],
                &["crate", "infrastructure"],
                &["crate", "interface"],
            ],
            Layer::Infrastructure => &[&["crate", "interface"]],
            Layer::Interface => &[
                &["sqlx"],
                &["reqwest"],
                &["diesel"],
                &["sea_orm"],
                &["mysql"],
                &["crate", "infrastructure"],
            ],
        }
    }

    fn label(self) -> &'static str {
        match self {
            Layer::Domain => "domain",
            Layer::Application => "application",
            Layer::Infrastructure => "infrastructure",
            Layer::Interface => "interface",
        }
    }
}

fn src_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src")
}

fn rust_files(root: &Path) -> Vec<PathBuf> {
    assert!(
        root.is_dir(),
        "required architecture directory is missing: {}",
        root.display()
    );

    let mut files = Vec::new();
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
    assert!(
        !files.is_empty(),
        "required architecture directory contains no Rust source files: {}",
        root.display()
    );
    files
}

fn validate_layout(root: &Path) {
    assert!(
        root.is_dir(),
        "src directory is missing: {}",
        root.display()
    );

    for layer in ["application", "infrastructure", "interface"] {
        rust_files(&root.join(layer));
    }

    let domains_root = root.join("domains");
    assert!(
        domains_root.is_dir(),
        "required architecture directory is missing: {}",
        domains_root.display()
    );

    let actual: BTreeSet<String> = fs::read_dir(&domains_root)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", domains_root.display()))
        .map(|entry| {
            let entry = entry.expect("domain directory entry must be readable");
            assert!(
                entry.path().is_dir(),
                "unexpected non-directory entry in domains/: {}",
                entry.path().display()
            );
            entry.file_name().to_string_lossy().into_owned()
        })
        .collect();

    let expected: BTreeSet<String> = DOMAINS.iter().map(|name| (*name).to_owned()).collect();
    assert_eq!(
        actual, expected,
        "domains/ must contain exactly the canonical 15 domain directories"
    );

    for domain in DOMAINS {
        rust_files(&domains_root.join(domain));
    }
}

fn path_segments(path: &SynPath) -> Vec<String> {
    path.segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect()
}

fn starts_with(path: &[String], prefix: &[&str]) -> bool {
    path.len() >= prefix.len()
        && path
            .iter()
            .zip(prefix.iter())
            .all(|(actual, expected)| actual == expected)
}

fn collect_use_tree_paths(tree: &UseTree, prefix: &[String], output: &mut Vec<Vec<String>>) {
    match tree {
        UseTree::Path(path) => {
            let mut next = prefix.to_vec();
            next.push(path.ident.to_string());
            collect_use_tree_paths(&path.tree, &next, output);
        }
        UseTree::Name(name) => {
            let mut path = prefix.to_vec();
            path.push(name.ident.to_string());
            output.push(path);
        }
        UseTree::Rename(rename) => {
            let mut path = prefix.to_vec();
            path.push(rename.ident.to_string());
            output.push(path);
        }
        UseTree::Glob(_) => output.push(prefix.to_vec()),
        UseTree::Group(group) => {
            for item in &group.items {
                collect_use_tree_paths(item, prefix, output);
            }
        }
    }
}

#[derive(Default)]
struct DependencyVisitor {
    paths: Vec<Vec<String>>,
}

impl<'ast> Visit<'ast> for DependencyVisitor {
    fn visit_path(&mut self, path: &'ast SynPath) {
        self.paths.push(path_segments(path));
        visit::visit_path(self, path);
    }

    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        collect_use_tree_paths(&item.tree, &[], &mut self.paths);
        visit::visit_item_use(self, item);
    }
}

fn parsed_paths(source: &str) -> Result<Vec<Vec<String>>, String> {
    let syntax = syn::parse_file(source).map_err(|error| error.to_string())?;
    let mut visitor = DependencyVisitor::default();
    visitor.visit_file(&syntax);
    Ok(visitor.paths)
}

fn layer_violations(source: &str, layer: Layer) -> Result<Vec<String>, String> {
    let paths = parsed_paths(source)?;
    let mut violations = Vec::new();

    for path in paths {
        for forbidden in layer.forbidden_prefixes() {
            if starts_with(&path, forbidden) {
                violations.push(format!(
                    "{} layer may not depend on {}",
                    layer.label(),
                    forbidden.join("::")
                ));
            }
        }
    }

    violations.sort();
    violations.dedup();
    Ok(violations)
}

fn cross_domain_violations(source: &str, owner: &str) -> Result<Vec<String>, String> {
    let paths = parsed_paths(source)?;
    let mut violations = Vec::new();

    for path in paths {
        if path.len() >= 3 && path[0] == "crate" && path[1] == "domains" {
            let target = &path[2];
            if DOMAINS.contains(&target.as_str()) && target != owner {
                violations.push(format!(
                    "domain {owner} directly references domain {target}; use an explicit provider-owned application contract"
                ));
            }
        }
    }

    violations.sort();
    violations.dedup();
    Ok(violations)
}

fn assert_layer_clean(root: &Path, layer: Layer) {
    for file in rust_files(root) {
        let source = fs::read_to_string(&file)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", file.display()));
        let violations = layer_violations(&source, layer)
            .unwrap_or_else(|error| panic!("cannot parse {}: {error}", file.display()));

        assert!(
            violations.is_empty(),
            "{}: {}",
            file.display(),
            violations.join("; ")
        );
    }
}

#[test]
fn required_architecture_layout_exists_and_is_populated() {
    validate_layout(&src_root());
}

#[test]
fn domain_layer_does_not_depend_on_frameworks_or_outer_layers() {
    assert_layer_clean(&src_root().join("domains"), Layer::Domain);
}

#[test]
fn application_layer_does_not_depend_on_transport_or_concrete_adapters() {
    assert_layer_clean(&src_root().join("application"), Layer::Application);
}

#[test]
fn infrastructure_does_not_depend_on_interface() {
    assert_layer_clean(&src_root().join("infrastructure"), Layer::Infrastructure);
}

#[test]
fn interface_layer_does_not_access_persistence_implementations() {
    assert_layer_clean(&src_root().join("interface"), Layer::Interface);
}

#[test]
fn domain_modules_do_not_import_other_domain_internals_directly() {
    let domains_root = src_root().join("domains");

    for owner in DOMAINS {
        for file in rust_files(&domains_root.join(owner)) {
            let source = fs::read_to_string(&file)
                .unwrap_or_else(|error| panic!("cannot read {}: {error}", file.display()));
            let violations = cross_domain_violations(&source, owner)
                .unwrap_or_else(|error| panic!("cannot parse {}: {error}", file.display()));

            assert!(
                violations.is_empty(),
                "{}: {}",
                file.display(),
                violations.join("; ")
            );
        }
    }
}

#[test]
fn positive_fixture_allows_comments_strings_and_same_domain_paths() {
    let source = r#"
        // crate::domains::sales::private::Repository is only a comment.
        const NOTE: &str = "crate::domains::sales::private::Repository";
        use crate::domains::pos::model::Cart;
        fn load() -> crate::domains::pos::model::Cart {
            crate::domains::pos::model::Cart
        }
    "#;

    assert!(cross_domain_violations(source, "pos").unwrap().is_empty());
}

#[test]
fn negative_fixture_detects_aliased_cross_domain_import() {
    let source = r#"
        use crate::domains::sales::internal::SaleRepository as Repository;
    "#;

    let violations = cross_domain_violations(source, "pos").unwrap();
    assert!(
        violations
            .iter()
            .any(|violation| violation.contains("domain sales")), 
        "aliased import was not detected: {violations:?}"
    );
}

#[test]
fn negative_fixture_detects_cross_domain_expression_path() {
    let source = r#"
        fn load() {
            crate::domains::settlements::internal::load_record();
        }
    "#;

    let violations = cross_domain_violations(source, "sales").unwrap();
    assert!(
        violations
            .iter()
            .any(|violation| violation.contains("domain settlements")), 
        "expression path was not detected: {violations:?}"
    );
}

#[test]
fn negative_fixture_detects_forbidden_framework_alias() {
    let source = r#"
        use axum as web;
    "#;

    let violations = layer_violations(source, Layer::Domain).unwrap();
    assert!(
        violations
            .iter()
            .any(|violation| violation.contains("axum")), 
        "aliased framework import was not detected: {violations:?}"
    );
}

#[test]
fn negative_fixture_detects_forbidden_type_path() {
    let source = r#"
        fn connect(pool: sqlx::MySqlPool) {}
    "#;

    let violations = layer_violations(source, Layer::Application).unwrap();
    assert!(
        violations
            .iter()
            .any(|violation| violation.contains("sqlx")), 
        "type path dependency was not detected: {violations:?}"
    );
}

#[test]
fn malformed_rust_fixture_fails_parsing_instead_of_passing() {
    let result = parsed_paths("use crate::domains::pos::{;");
    assert!(result.is_err(), "malformed Rust must fail the guard parser");
}
