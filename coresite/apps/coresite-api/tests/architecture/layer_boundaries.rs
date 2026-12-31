use std::path::Path;

use super::support::{ResolvedModule, resolve_crate_modules};

/// Layer arsitektur CoreSite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Layer {
    Domain,
    Application,
    Infrastructure,
    Interface,
}

impl Layer {
    fn name(self) -> &'static str {
        match self {
            Self::Domain => "domain",
            Self::Application => "application",
            Self::Infrastructure => "infrastructure",
            Self::Interface => "interface",
        }
    }
}

/// Menentukan layer berdasarkan path modul.
/// Menentukan layer berdasarkan path modul.
fn layer_from_module_path(module_path: &[String]) -> Option<Layer> {
    match module_path {
        // Domain dan application harus berada tepat di bawah:
        // domains/<domain>/<layer>
        [root, domain, layer, ..]
            if root == "domains"
                && super::domain_boundaries::DOMAINS.contains(&domain.as_str()) =>
        {
            match layer.as_str() {
                "domain" => Some(Layer::Domain),
                "application" => Some(Layer::Application),
                _ => None,
            }
        }

        // Layer tingkat aplikasi global.
        [root, ..] if root == "application" => Some(Layer::Application),

        // Layer infrastruktur global.
        [root, ..] if root == "infrastructure" => Some(Layer::Infrastructure),

        // Layer antarmuka global.
        [root, ..] if root == "interface" => Some(Layer::Interface),

        _ => None,
    }
}

/// Menentukan layer tujuan dependency.
fn resolve_dependency_path(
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

        _ => return None,
    };

    resolved.extend(dependency.iter().skip(start_index).cloned());

    Some(resolved)
}

fn layer_from_dependency_path(current_module: &[String], dependency: &[String]) -> Option<Layer> {
    let resolved = resolve_dependency_path(current_module, dependency)?;

    layer_from_module_path(&resolved)
}

/// Memeriksa apakah dependency antar-layer diperbolehkan.
///
/// Kebijakan:
/// - Domain hanya boleh bergantung pada domain.
/// - Application boleh bergantung pada domain dan application.
/// - Infrastructure boleh bergantung pada domain, application,
///   dan infrastructure.
/// - Interface boleh bergantung pada application dan domain.
/// - Interface tidak boleh bergantung langsung pada infrastructure.
fn is_layer_dependency_allowed(source: Layer, target: Layer) -> bool {
    match source {
        Layer::Domain => {
            matches!(target, Layer::Domain)
        }

        Layer::Application => {
            matches!(target, Layer::Domain | Layer::Application)
        }

        Layer::Infrastructure => {
            matches!(
                target,
                Layer::Domain | Layer::Application | Layer::Infrastructure
            )
        }

        Layer::Interface => {
            matches!(target, Layer::Domain | Layer::Application)
        }
    }
}

/// Mengumpulkan pelanggaran dependency antar-layer.
pub(super) fn resolved_layer_violations(source_root: &Path) -> Result<Vec<String>, String> {
    let modules = resolve_crate_modules(source_root)?;
    let mut violations = Vec::new();

    for module in &modules {
        collect_layer_violations(module, &mut violations);
    }

    violations.sort();
    violations.dedup();

    Ok(violations)
}

fn collect_layer_violations(module: &ResolvedModule, violations: &mut Vec<String>) {
    let source_layer = layer_from_module_path(&module.module_path);

    if let Some(source_layer) = source_layer {
        for dependency in &module.dependencies {
            let target_layer =
                layer_from_dependency_path(&module.module_path, &dependency.segments);

            let Some(target_layer) = target_layer else {
                continue;
            };

            if !is_layer_dependency_allowed(source_layer, target_layer) {
                violations.push(format!(
                    "Forbidden architecture dependency: {} -> {} in {} at line {}",
                    source_layer.name(),
                    target_layer.name(),
                    module.source_file.display(),
                    dependency.line,
                ));
            }
        }
    }

    for child in &module.children {
        collect_layer_violations(child, violations);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|part| (*part).to_owned()).collect()
    }

    #[test]
    fn identifies_domain_layer() {
        let module = path(&["domains", "pos", "domain", "entities"]);

        assert_eq!(layer_from_module_path(&module), Some(Layer::Domain));
    }

    #[test]
    fn identifies_application_layer() {
        let module = path(&["domains", "pos", "application", "services"]);

        assert_eq!(layer_from_module_path(&module), Some(Layer::Application));
    }

    #[test]
    fn identifies_infrastructure_layer() {
        let module = path(&["infrastructure", "database"]);

        assert_eq!(layer_from_module_path(&module), Some(Layer::Infrastructure));
    }

    #[test]
    fn identifies_interface_layer() {
        let module = path(&["interface", "http", "handlers"]);

        assert_eq!(layer_from_module_path(&module), Some(Layer::Interface));
    }

    #[test]
    fn ignores_unclassified_module() {
        let module = path(&["shared", "utilities"]);

        assert_eq!(layer_from_module_path(&module), None);
    }

    #[test]
    fn domain_cannot_depend_on_infrastructure() {
        assert!(!is_layer_dependency_allowed(
            Layer::Domain,
            Layer::Infrastructure,
        ));
    }

    #[test]
    fn domain_cannot_depend_on_interface() {
        assert!(!is_layer_dependency_allowed(
            Layer::Domain,
            Layer::Interface,
        ));
    }

    #[test]
    fn application_can_depend_on_domain() {
        assert!(is_layer_dependency_allowed(
            Layer::Application,
            Layer::Domain,
        ));
    }

    #[test]
    fn application_cannot_depend_on_infrastructure() {
        assert!(!is_layer_dependency_allowed(
            Layer::Application,
            Layer::Infrastructure,
        ));
    }

    #[test]
    fn infrastructure_can_depend_on_application() {
        assert!(is_layer_dependency_allowed(
            Layer::Infrastructure,
            Layer::Application,
        ));
    }

    #[test]
    fn interface_can_depend_on_application() {
        assert!(is_layer_dependency_allowed(
            Layer::Interface,
            Layer::Application,
        ));
    }

    #[test]
    fn interface_cannot_depend_on_infrastructure() {
        assert!(!is_layer_dependency_allowed(
            Layer::Interface,
            Layer::Infrastructure,
        ));
    }

    #[test]
    fn resolves_crate_qualified_infrastructure_path() {
        let current = path(&["domains", "pos", "application"]);
        let dependency = path(&["crate", "infrastructure", "database"]);

        assert_eq!(
            layer_from_dependency_path(&current, &dependency),
            Some(Layer::Infrastructure)
        );
    }

    #[test]
    fn resolves_self_qualified_domain_path() {
        let current = path(&["domains", "pos", "application"]);
        let dependency = path(&["self", "services"]);

        assert_eq!(
            layer_from_dependency_path(&current, &dependency),
            Some(Layer::Application)
        );
    }

    #[test]
    fn resolves_super_qualified_domain_path() {
        let current = path(&["domains", "pos", "application"]);
        let dependency = path(&["super", "domain", "entities"]);

        assert_eq!(
            layer_from_dependency_path(&current, &dependency),
            Some(Layer::Domain)
        );
    }

    #[test]
    fn resolves_super_super_qualified_infrastructure_path() {
        let current = path(&["domains", "pos", "application"]);
        let dependency = path(&["super", "super", "super", "infrastructure", "database"]);

        assert_eq!(
            layer_from_dependency_path(&current, &dependency),
            Some(Layer::Infrastructure)
        );
    }

    #[test]
    fn resolves_super_super_to_domains_root() {
        let current = path(&["domains", "pos", "application"]);
        let dependency = path(&["super", "super", "sales", "application"]);

        assert_eq!(
            resolve_dependency_path(&current, &dependency),
            Some(path(&["domains", "sales", "application"]))
        );
    }

    #[test]
    fn resolves_three_super_segments_to_crate_root() {
        let current = path(&["domains", "pos", "application"]);
        let dependency = path(&["super", "super", "super", "infrastructure", "database"]);

        assert_eq!(
            resolve_dependency_path(&current, &dependency),
            Some(path(&["infrastructure", "database"]))
        );
    }

    #[test]
    fn preserves_application_layer_for_nested_domain_named_module() {
        let module = path(&["domains", "pos", "application", "features", "domain"]);

        assert_eq!(layer_from_module_path(&module), Some(Layer::Application));
    }

    #[test]
    fn does_not_classify_nested_application_segment_as_application_layer() {
        let module = path(&["domains", "pos", "domain", "entities", "application"]);

        assert_eq!(layer_from_module_path(&module), Some(Layer::Domain));
    }
}
