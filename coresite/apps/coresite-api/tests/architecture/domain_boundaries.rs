use std::path::Path;

use super::support::{ResolvedModule, resolve_crate_modules};

/// Domain bisnis resmi CoreSite.
///
/// Daftar ini merupakan katalog domain, bukan daftar crate.
pub(super) const DOMAINS: &[&str] = &[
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

/// Menghasilkan daftar pelanggaran ketika sebuah domain mengimpor
/// implementasi internal domain lain secara langsung.
pub(super) fn resolved_cross_domain_violations(source_root: &Path) -> Result<Vec<String>, String> {
    let modules = resolve_crate_modules(source_root)?;
    let mut violations = Vec::new();

    for module in &modules {
        collect_cross_domain_violations(module, &mut violations);
    }

    violations.sort();
    violations.dedup();

    Ok(violations)
}

fn collect_cross_domain_violations(module: &ResolvedModule, violations: &mut Vec<String>) {
    if let Some(source_domain) = domain_from_module_path(&module.module_path) {
        for dependency in &module.dependencies {
            let Some(target_domain) =
                resolve_domain_dependency(&module.module_path, &dependency.segments)
            else {
                continue;
            };

            if source_domain != target_domain {
                violations.push(format!(
                    "Domain '{}' directly references internal modules of domain '{}' \
                     in {} at line {}",
                    source_domain,
                    target_domain,
                    module.source_file.display(),
                    dependency.line,
                ));
            }
        }
    }

    for child in &module.children {
        collect_cross_domain_violations(child, violations);
    }
}

/// Mengidentifikasi domain berdasarkan posisi modul dalam crate.
///
/// Hanya struktur berikut yang dianggap sebagai domain:
/// `crate::domains::<domain>::...`
fn domain_from_module_path(module_path: &[String]) -> Option<&str> {
    let [root, domain, ..] = module_path else {
        return None;
    };

    if root != "domains" {
        return None;
    }

    DOMAINS
        .iter()
        .copied()
        .find(|candidate| *candidate == domain)
}

/// Menyelesaikan dependency menjadi domain tujuan.
///
/// Mendukung:
/// - `crate::domains::sales::...`
/// - `domains::sales::...`
/// - `self::...`
/// - `super::...`
///
/// Hanya path yang secara struktural menunjuk ke
/// `crate::domains::<domain>::...` yang diklasifikasikan.
fn resolve_domain_dependency(
    current_module: &[String],
    dependency: &[String],
) -> Option<&'static str> {
    let resolved_path = normalize_dependency_path(current_module, dependency)?;

    let [root, target_domain, ..] = resolved_path.as_slice() else {
        return None;
    };

    if root != "domains" {
        return None;
    }

    DOMAINS
        .iter()
        .copied()
        .find(|candidate| *candidate == target_domain)
}

/// Mengubah path dependency menjadi path modul relatif terhadap root crate.
///
/// `crate` -> root crate
/// `self`  -> modul saat ini
/// `super` -> parent module
fn normalize_dependency_path(
    current_module: &[String],
    dependency: &[String],
) -> Option<Vec<String>> {
    let first = dependency.first()?.as_str();

    let (mut resolved, start_index) = match first {
        "crate" => (Vec::new(), 1),

        "self" => (current_module.to_vec(), 1),

        "super" => {
            let mut resolved = current_module.to_vec();
            let mut index = 0;

            while dependency
                .get(index)
                .is_some_and(|segment| segment == "super")
            {
                resolved.pop()?;
                index += 1;
            }

            (resolved, index)
        }

        // `domains::...` diperlakukan sebagai path root
        // hanya berdasarkan kebijakan layout crate CoreSite.
        "domains" => (Vec::new(), 0),

        _ => return None,
    };

    resolved.extend(dependency.iter().skip(start_index).cloned());

    Some(resolved)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|part| (*part).to_owned()).collect()
    }

    #[test]
    fn domain_catalog_contains_fifteen_domains() {
        assert_eq!(DOMAINS.len(), 15);
    }

    #[test]
    fn domain_catalog_has_no_duplicate_entries() {
        let mut unique = DOMAINS.to_vec();
        unique.sort_unstable();
        unique.dedup();

        assert_eq!(unique.len(), DOMAINS.len());
    }

    #[test]
    fn identifies_domain_from_module_path() {
        let module = path(&["domains", "pos", "application"]);

        assert_eq!(domain_from_module_path(&module), Some("pos"));
    }

    #[test]
    fn ignores_non_domain_module_paths() {
        let module = path(&["infrastructure", "database"]);

        assert_eq!(domain_from_module_path(&module), None);
    }

    #[test]
    fn ignores_nested_domains_segment() {
        let module = path(&["shared", "domains", "sales", "application"]);

        assert_eq!(domain_from_module_path(&module), None);
    }

    #[test]
    fn ignores_unknown_domain_names() {
        let module = path(&["domains", "unknown", "application"]);

        assert_eq!(domain_from_module_path(&module), None);
    }

    #[test]
    fn resolves_crate_qualified_domain_dependency() {
        let current = path(&["domains", "pos", "application"]);
        let dependency = path(&["crate", "domains", "sales", "domain"]);

        assert_eq!(
            resolve_domain_dependency(&current, &dependency),
            Some("sales")
        );
    }

    #[test]
    fn resolves_domains_qualified_dependency() {
        let current = path(&["domains", "pos"]);
        let dependency = path(&["domains", "sales", "domain"]);

        assert_eq!(
            resolve_domain_dependency(&current, &dependency),
            Some("sales")
        );
    }

    #[test]
    fn resolves_self_qualified_dependency() {
        let current = path(&["domains", "pos"]);
        let dependency = path(&["self", "application"]);

        assert_eq!(
            resolve_domain_dependency(&current, &dependency),
            Some("pos")
        );
    }

    #[test]
    fn resolves_super_qualified_dependency() {
        let current = path(&["domains", "pos", "application"]);
        let dependency = path(&["super", "domain", "entities"]);

        assert_eq!(
            resolve_domain_dependency(&current, &dependency),
            Some("pos")
        );
    }

    #[test]
    fn resolves_super_super_to_domains_root() {
        let current = path(&["domains", "pos", "application"]);
        let dependency = path(&["super", "super", "sales", "domain"]);

        assert_eq!(
            resolve_domain_dependency(&current, &dependency),
            Some("sales")
        );
    }

    #[test]
    fn rejects_path_that_escapes_crate_root() {
        let current = path(&["domains", "pos"]);
        let dependency = path(&["super", "super", "super", "domains", "sales"]);

        assert_eq!(resolve_domain_dependency(&current, &dependency), None);
    }

    #[test]
    fn ignores_unknown_domain_dependency() {
        let current = path(&["domains", "pos"]);
        let dependency = path(&["crate", "domains", "unknown", "domain"]);

        assert_eq!(resolve_domain_dependency(&current, &dependency), None);
    }

    #[test]
    fn ignores_nested_domains_dependency() {
        let current = path(&["domains", "pos"]);
        let dependency = path(&["crate", "shared", "domains", "sales"]);

        assert_eq!(resolve_domain_dependency(&current, &dependency), None);
    }

    #[test]
    fn ignores_external_crate_dependency() {
        let current = path(&["domains", "pos"]);
        let dependency = path(&["serde", "Serialize"]);

        assert_eq!(resolve_domain_dependency(&current, &dependency), None);
    }
}
