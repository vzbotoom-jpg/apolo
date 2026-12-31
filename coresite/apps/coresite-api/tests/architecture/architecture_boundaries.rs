//! AST-based architecture guards for the CoreSite modular monolith.
//!
//! These checks validate the expected source layout and inspect parsed Rust
//! syntax. They are guardrails, not a substitute for compiler visibility,
//! dependency-crate boundaries, or architectural review.

// Deklarasi modul
mod dependency_graph;
mod domain_boundaries;
mod layer_boundaries;
mod support;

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

    let mut actual = BTreeSet::new();

    for entry in fs::read_dir(&domains_root)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", domains_root.display()))
    {
        let entry = entry.expect("domain directory entry must be readable");
        let path = entry.path();
        let file_type = entry
            .file_type()
            .unwrap_or_else(|error| panic!("cannot inspect {}: {error}", path.display()));

        if file_type.is_dir() {
            let name = entry.file_name().to_string_lossy().into_owned();
            assert!(
                actual.insert(name.clone()),
                "duplicate domain directory: {name}"
            );
        } else if file_type.is_file() && entry.file_name().to_string_lossy() == "mod.rs" {
            continue;
        } else {
            panic!("unexpected entry in domains/: {}", path.display());
        }
    }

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
        UseTree::Glob(_) => {
            let mut path = prefix.to_vec();
            path.push("*".to_owned());
            output.push(path);
        }
        UseTree::Group(group) => {
            for item in &group.items {
                collect_use_tree_paths(item, prefix, output);
            }
        }
    }
}

#[derive(Debug, Clone)]
struct LocatedPath {
    path: Vec<String>,
    module_path: Vec<String>,
}

struct DependencyVisitor {
    paths: Vec<LocatedPath>,
    module_path: Vec<String>,
}

impl DependencyVisitor {
    fn new(module_path: Vec<String>) -> Self {
        Self {
            paths: Vec::new(),
            module_path,
        }
    }

    fn record_path(&mut self, path: Vec<String>) {
        self.paths.push(LocatedPath {
            path,
            module_path: self.module_path.clone(),
        });
    }
}

impl<'ast> Visit<'ast> for DependencyVisitor {
    fn visit_path(&mut self, path: &'ast SynPath) {
        self.record_path(path_segments(path));
        visit::visit_path(self, path);
    }

    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        let mut paths = Vec::new();
        collect_use_tree_paths(&item.tree, &[], &mut paths);

        for path in paths {
            self.record_path(path);
        }
    }

    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        if let Some((_, items)) = &item.content {
            self.module_path.push(item.ident.to_string());

            for nested_item in items {
                self.visit_item(nested_item);
            }

            self.module_path.pop();
        }
    }
}

fn parsed_paths(source: &str) -> Result<Vec<Vec<String>>, String> {
    let syntax = syn::parse_file(source).map_err(|error| error.to_string())?;

    let mut visitor = DependencyVisitor::new(Vec::new());
    visitor.visit_file(&syntax);

    Ok(visitor
        .paths
        .into_iter()
        .map(|located| located.path)
        .collect())
}

fn parsed_located_paths(
    source: &str,
    module_path: Vec<String>,
) -> Result<Vec<LocatedPath>, String> {
    let syntax = syn::parse_file(source).map_err(|error| error.to_string())?;

    let mut visitor = DependencyVisitor::new(module_path);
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
        if path.len() < 2 || path[0] != "crate" || path[1] != "domains" {
            continue;
        }

        if path.len() == 3 && path[2] == "*" {
            violations.push(
                "domain wildcard import crate::domains::* is forbidden; \
                 import an explicit domain contract"
                    .to_owned(),
            );
            continue;
        }

        if path.len() >= 3 {
            let target = &path[2];

            if DOMAINS.contains(&target.as_str()) && target != owner {
                violations.push(format!(
                    "domain {owner} directly references domain {target}; \
                     use an explicit provider-owned application contract"
                ));
            }
        }
    }

    violations.sort();
    violations.dedup();

    Ok(violations)
}

fn resolve_domain_path(
    path: &[String],
    module_path: &[String],
) -> Result<Option<Vec<String>>, String> {
    let Some(first) = path.first().map(String::as_str) else {
        return Ok(None);
    };

    match first {
        "crate" => Ok(Some(path[1..].to_vec())),

        "self" => {
            if module_path.len() < 2 || module_path.first().map(String::as_str) != Some("domains") {
                return Err("cannot resolve self path outside a domain module".to_owned());
            }

            let mut resolved = module_path.to_vec();
            resolved.extend(path[1..].iter().cloned());

            Ok(Some(resolved))
        }

        "super" => {
            if module_path.len() < 2 || module_path.first().map(String::as_str) != Some("domains") {
                return Err("cannot resolve super path outside a domain module".to_owned());
            }

            let mut resolved = module_path.to_vec();
            let mut index = 0;

            while path.get(index).is_some_and(|segment| segment == "super") {
                if resolved.len() <= 1 {
                    return Err("relative path attempts to escape its domain root".to_owned());
                }

                resolved.pop();
                index += 1;
            }

            resolved.extend(path[index..].iter().cloned());

            Ok(Some(resolved))
        }

        "domains" => Ok(Some(path.to_vec())),

        _ => Ok(None),
    }
}

fn resolved_cross_domain_violations(
    source: &str,
    owner: &str,
    module_path: &[String],
) -> Result<Vec<String>, String> {
    if module_path.len() < 2
        || module_path.first().map(String::as_str) != Some("domains")
        || module_path.get(1).map(String::as_str) != Some(owner)
    {
        return Err(format!(
            "invalid module path for domain {owner}: {}",
            module_path.join("::")
        ));
    }

    let paths = parsed_located_paths(source, module_path.to_vec())?;
    let mut violations = Vec::new();

    for located in paths {
        let resolved = match resolve_domain_path(&located.path, &located.module_path) {
            Ok(Some(resolved)) => resolved,
            Ok(None) => continue,
            Err(reason) => {
                violations.push(format!(
                    "domain {owner} contains an unresolved internal path \
                     {}: {reason}",
                    located.path.join("::")
                ));
                continue;
            }
        };

        if resolved.first().map(String::as_str) != Some("domains") {
            continue;
        }

        if resolved.len() == 2 && resolved[1] == "*" {
            violations.push(
                "domain wildcard import crate::domains::* is forbidden; \
                 import an explicit domain contract"
                    .to_owned(),
            );
            continue;
        }

        if resolved.len() >= 2 {
            let target = &resolved[1];

            if DOMAINS.contains(&target.as_str()) && target != owner {
                violations.push(format!(
                    "domain {owner} directly references domain {target}; \
                     use an explicit provider-owned application contract"
                ));
            }
        }
    }

    violations.sort();
    violations.dedup();

    Ok(violations)
}

fn domain_module_path(file: &Path, domains_root: &Path) -> Result<Vec<String>, String> {
    let relative = file
        .strip_prefix(domains_root)
        .map_err(|error| error.to_string())?;

    let components: Vec<String> = relative
        .components()
        .filter_map(|component| component.as_os_str().to_str().map(str::to_owned))
        .collect();

    if components.len() < 2 {
        return Err(format!("invalid domain source path: {}", file.display()));
    }

    let mut module_path = vec!["domains".to_owned()];

    if components.last().is_some_and(|name| name == "mod.rs") {
        module_path.extend(components[..components.len() - 1].iter().cloned());
    } else {
        let mut module_components = components.clone();

        let filename = module_components
            .pop()
            .ok_or("missing Rust source filename")?;

        let module_name = Path::new(&filename)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or("invalid Rust module filename")?;

        module_path.extend(module_components);
        module_path.push(module_name.to_owned());
    }

    Ok(module_path)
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

            let module_path = domain_module_path(&file, &domains_root)
                .unwrap_or_else(|error| panic!("cannot resolve {}: {error}", file.display()));

            let violations = resolved_cross_domain_violations(&source, owner, &module_path)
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

#[test]
fn negative_fixture_detects_cross_domain_wildcard_import() {
    let source = r#"
        use crate::domains::*;
    "#;

    let violations = cross_domain_violations(source, "pos").unwrap();

    assert!(
        violations
            .iter()
            .any(|violation| { violation.contains("wildcard") }),
        "cross-domain wildcard import was not detected: {violations:?}"
    );
}

#[test]
fn negative_fixture_detects_grouped_cross_domain_import() {
    let source = r#"
        use crate::domains::sales::{
            Sale,
            internal::SaleRepository,
        };
    "#;

    let violations = cross_domain_violations(source, "pos").unwrap();

    assert!(
        violations
            .iter()
            .any(|violation| { violation.contains("domain sales") }),
        "grouped cross-domain import was not detected: {violations:?}"
    );
}

#[test]
fn positive_fixture_allows_same_domain_wildcard_import() {
    let source = r#"
        use crate::domains::pos::*;
    "#;

    assert!(cross_domain_violations(source, "pos").unwrap().is_empty());
}

#[test]
fn positive_fixture_allows_relative_import_within_same_domain() {
    let source = r#"
        use super::model::Cart;
    "#;

    let module_path = vec![
        "domains".to_owned(),
        "pos".to_owned(),
        "application".to_owned(),
    ];

    let violations = resolved_cross_domain_violations(source, "pos", &module_path).unwrap();

    assert!(
        violations.is_empty(),
        "same-domain relative import was incorrectly rejected: {violations:?}"
    );
}

#[test]
fn negative_fixture_detects_relative_import_to_another_domain() {
    let source = r#"
        use super::super::sales::internal::SaleRepository;
    "#;

    let module_path = vec![
        "domains".to_owned(),
        "pos".to_owned(),
        "application".to_owned(),
    ];

    let violations = resolved_cross_domain_violations(source, "pos", &module_path).unwrap();

    assert!(
        violations.iter().any(|v| v.contains("domain sales")),
        "relative cross-domain import was not detected: {violations:?}"
    );
}

#[test]
fn relative_path_resolves_same_domain_parent_module() {
    let path = vec!["super".to_owned(), "model".to_owned(), "Cart".to_owned()];

    let module_path = vec![
        "domains".to_owned(),
        "pos".to_owned(),
        "application".to_owned(),
    ];

    let resolved = resolve_domain_path(&path, &module_path);

    assert_eq!(
        resolved,
        Ok(Some(vec![
            "domains".to_owned(),
            "pos".to_owned(),
            "model".to_owned(),
            "Cart".to_owned(),
        ]))
    );
}

#[test]
fn relative_path_resolves_cross_domain_parent_module() {
    let path = vec![
        "super".to_owned(),
        "super".to_owned(),
        "sales".to_owned(),
        "internal".to_owned(),
    ];

    let module_path = vec![
        "domains".to_owned(),
        "pos".to_owned(),
        "application".to_owned(),
    ];

    let resolved = resolve_domain_path(&path, &module_path);

    assert_eq!(
        resolved,
        Ok(Some(vec![
            "domains".to_owned(),
            "sales".to_owned(),
            "internal".to_owned(),
        ]))
    );

    let source = r#"
        use super::super::sales::internal::SalesService;
    "#;

    let violations = resolved_cross_domain_violations(source, "pos", &module_path).unwrap();

    assert!(
        violations.iter().any(|v| v.contains("domain sales")),
        "relative cross-domain import was not detected: {violations:?}"
    );
}

#[test]
fn relative_path_rejects_escape_above_domain_root() {
    let path = vec![
        "super".to_owned(),
        "super".to_owned(),
        "super".to_owned(),
        "sales".to_owned(),
    ];

    let module_path = vec![
        "domains".to_owned(),
        "pos".to_owned(),
        "application".to_owned(),
    ];

    let resolved = resolve_domain_path(&path, &module_path);

    assert!(resolved.is_err());
}

#[test]
fn negative_fixture_detects_cross_domain_reexport() {
    let source = r#"
        pub use crate::domains::sales::application::SalesService;
    "#;

    let module_path = vec![
        "domains".to_owned(),
        "pos".to_owned(),
        "application".to_owned(),
    ];

    let violations =
        resolved_cross_domain_violations(source, "pos", &module_path).expect("source should parse");

    assert!(
        violations.iter().any(|v| v.contains("domain sales")),
        "cross-domain re-export was not detected: {violations:?}"
    );
}

#[test]
fn positive_fixture_allows_same_domain_reexport() {
    let source = r#"
        pub use crate::domains::pos::model::Cart;
    "#;

    let module_path = vec![
        "domains".to_owned(),
        "pos".to_owned(),
        "application".to_owned(),
    ];

    let violations =
        resolved_cross_domain_violations(source, "pos", &module_path).expect("source should parse");

    assert!(violations.is_empty());
}

#[test]
fn negative_fixture_detects_absolute_domains_path() {
    let source = r#"
        use domains::sales::application::SalesService;
    "#;

    let module_path = vec![
        "domains".to_owned(),
        "pos".to_owned(),
        "application".to_owned(),
    ];

    let violations =
        resolved_cross_domain_violations(source, "pos", &module_path).expect("source should parse");

    assert!(
        violations.iter().any(|v| v.contains("domain sales")),
        "absolute cross-domain path was not detected: {violations:?}"
    );
}

#[test]
fn positive_fixture_allows_external_crate_paths() {
    let source = r#"
        use serde::Serialize;
        use std::collections::HashMap;
    "#;

    let module_path = vec![
        "domains".to_owned(),
        "pos".to_owned(),
        "application".to_owned(),
    ];

    let violations =
        resolved_cross_domain_violations(source, "pos", &module_path).expect("source should parse");

    assert!(
        violations.is_empty(),
        "external crate paths must not be treated as internal domains: {violations:?}"
    );
}

#[test]
fn negative_fixture_detects_inline_cross_domain_module_reference() {
    let source = r#"
        mod integration {
            use crate::domains::sales::application::SalesService;
        }
    "#;

    let module_path = vec![
        "domains".to_owned(),
        "pos".to_owned(),
        "application".to_owned(),
    ];

    let violations =
        resolved_cross_domain_violations(source, "pos", &module_path).expect("source should parse");

    assert!(
        violations.iter().any(|v| v.contains("domain sales")),
        "inline cross-domain dependency was not detected: {violations:?}"
    );
}

#[test]
fn positive_fixture_allows_relative_import_inside_inline_module() {
    let source = r#"
        mod integration {
            use super::model::Cart;
        }
    "#;

    let module_path = vec![
        "domains".to_owned(),
        "pos".to_owned(),
        "application".to_owned(),
    ];

    let violations =
        resolved_cross_domain_violations(source, "pos", &module_path).expect("source should parse");

    assert!(
        violations.is_empty(),
        "same-domain inline import was incorrectly rejected: {violations:?}"
    );
}

#[test]
fn negative_fixture_detects_relative_cross_domain_import_inside_inline_module() {
    let source = r#"
        mod integration {
            use super::super::super::sales::application::SalesService;
        }
    "#;

    let module_path = vec![
        "domains".to_owned(),
        "pos".to_owned(),
        "application".to_owned(),
    ];

    let violations =
        resolved_cross_domain_violations(source, "pos", &module_path).expect("source should parse");

    assert!(
        violations.iter().any(|v| v.contains("domain sales")),
        "inline relative cross-domain import was not detected: {violations:?}"
    );
}

#[test]
fn domain_modules_do_not_access_other_domain_internals() {
    let crate_root = src_root().join("lib.rs");

    let violations = domain_boundaries::resolved_cross_domain_violations(&crate_root)
        .unwrap_or_else(|error| panic!("cannot inspect domain architecture: {error}"));

    assert!(
        violations.is_empty(),
        "cross-domain architecture violations:\n{}",
        violations.join("\n")
    );
}

#[test]
fn architecture_layers_follow_dependency_rules() {
    let crate_root = src_root().join("lib.rs");

    let violations = layer_boundaries::resolved_layer_violations(&crate_root)
        .unwrap_or_else(|error| panic!("cannot inspect layer architecture: {error}"));

    assert!(
        violations.is_empty(),
        "architecture layer violations:\n{}",
        violations.join("\n")
    );
}
