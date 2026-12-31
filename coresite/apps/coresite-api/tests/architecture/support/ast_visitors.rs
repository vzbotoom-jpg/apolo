use syn::{
    File, Item, UseTree,
    spanned::Spanned,
    visit::{self, Visit},
};

/// Dependency yang ditemukan pada source code Rust.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LocatedPath {
    pub(crate) segments: Vec<String>,
    pub(crate) line: usize,
}

/// Mengumpulkan dependency dari AST Rust.
#[derive(Default)]
pub(crate) struct DependencyVisitor {
    paths: Vec<LocatedPath>,

    /// Menentukan apakah isi inline module ikut dikunjungi.
    descend_inline_modules: bool,
}

impl DependencyVisitor {
    fn record_path(&mut self, segments: Vec<String>, line: usize) {
        if segments.is_empty() {
            return;
        }

        self.paths.push(LocatedPath { segments, line });
    }

    fn visit_use_tree(&mut self, tree: &UseTree, prefix: &mut Vec<String>, line: usize) {
        match tree {
            UseTree::Path(path) => {
                prefix.push(path.ident.to_string());
                self.visit_use_tree(&path.tree, prefix, line);
                prefix.pop();
            }

            UseTree::Name(name) => {
                let mut segments = prefix.clone();
                segments.push(name.ident.to_string());
                self.record_path(segments, line);
            }

            UseTree::Rename(rename) => {
                let mut segments = prefix.clone();
                segments.push(rename.ident.to_string());
                self.record_path(segments, line);
            }

            UseTree::Glob(_) => {
                let mut segments = prefix.clone();
                segments.push("*".to_owned());
                self.record_path(segments, line);
            }

            UseTree::Group(group) => {
                for item in &group.items {
                    self.visit_use_tree(item, prefix, line);
                }
            }
        }
    }
}

impl<'ast> Visit<'ast> for DependencyVisitor {
    /// Mengumpulkan dependency dari use statement.
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        let line = item.use_token.span.start().line;

        self.visit_use_tree(&item.tree, &mut Vec::new(), line);

        // Tetap kunjungi atribut dan visibility.
        visit::visit_item_use(self, item);
    }

    /// Mengumpulkan dependency dari extern crate.
    fn visit_item_extern_crate(&mut self, item: &'ast syn::ItemExternCrate) {
        let line = item.extern_token.span.start().line;

        self.record_path(vec![item.ident.to_string()], line);

        visit::visit_item_extern_crate(self, item);
    }

    /// Mengumpulkan seluruh path dalam tipe, ekspresi,
    /// pemanggilan fungsi, dan struktur AST lainnya.
    fn visit_path(&mut self, path: &'ast syn::Path) {
        let segments = path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect();

        let line = path.span().start().line;

        self.record_path(segments, line);

        visit::visit_path(self, path);
    }

    /// Mengontrol apakah inline module dikunjungi.
    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        if self.descend_inline_modules {
            visit::visit_item_mod(self, item);
        }
    }
}

/// Mengumpulkan dependency langsung dari source code.
///
/// Isi inline child module tidak dikunjungi secara rekursif.
pub(crate) fn parsed_direct_located_paths(source: &str) -> Result<Vec<LocatedPath>, String> {
    let syntax =
        syn::parse_file(source).map_err(|error| format!("Rust syntax parsing failed: {error}"))?;

    direct_located_paths_from_file(&syntax)
}

/// Mengumpulkan dependency langsung dari AST sebuah file.
pub(crate) fn direct_located_paths_from_file(syntax: &File) -> Result<Vec<LocatedPath>, String> {
    direct_located_paths_from_items(&syntax.items)
}

/// Mengumpulkan dependency langsung dari daftar AST items.
///
/// ItemMod dilewati karena ModuleResolver memproses
/// setiap child module sebagai node terpisah.
pub(crate) fn direct_located_paths_from_items(items: &[Item]) -> Result<Vec<LocatedPath>, String> {
    let mut visitor = DependencyVisitor {
        paths: Vec::new(),
        descend_inline_modules: false,
    };

    for item in items {
        visitor.visit_item(item);
    }

    sort_located_paths(&mut visitor.paths);

    Ok(visitor.paths)
}

/// Mengumpulkan dependency secara rekursif dari seluruh AST.
///
/// Berbeda dari parsed_direct_located_paths, fungsi ini
/// juga mengunjungi isi inline module.
pub(crate) fn parsed_located_paths(source: &str) -> Result<Vec<LocatedPath>, String> {
    let syntax =
        syn::parse_file(source).map_err(|error| format!("Rust syntax parsing failed: {error}"))?;

    let mut visitor = DependencyVisitor {
        paths: Vec::new(),
        descend_inline_modules: true,
    };

    visitor.visit_file(&syntax);

    sort_located_paths(&mut visitor.paths);

    Ok(visitor.paths)
}

/// Mengurutkan dependency berdasarkan nomor baris dan path.
fn sort_located_paths(paths: &mut [LocatedPath]) {
    paths.sort_by(|left, right| {
        left.line
            .cmp(&right.line)
            .then_with(|| left.segments.cmp(&right.segments))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_simple_use_statement() {
        let source = r#"
            use crate::domains::pos::domain::Sale;
        "#;

        let paths = parsed_located_paths(source).unwrap();

        assert!(
            paths
                .iter()
                .any(|path| { path.segments == vec!["crate", "domains", "pos", "domain", "Sale"] })
        );
    }

    #[test]
    fn collects_grouped_use_statement() {
        let source = r#"
            use crate::domains::pos::domain::{
                Sale,
                SaleItem,
            };
        "#;

        let paths = parsed_located_paths(source).unwrap();

        assert!(
            paths
                .iter()
                .any(|path| { path.segments.last().is_some_and(|name| name == "Sale") })
        );

        assert!(
            paths
                .iter()
                .any(|path| { path.segments.last().is_some_and(|name| name == "SaleItem") })
        );
    }

    #[test]
    fn collects_glob_import() {
        let source = r#"
            use crate::domains::sales::domain::*;
        "#;

        let paths = parsed_located_paths(source).unwrap();

        assert!(
            paths
                .iter()
                .any(|path| { path.segments == vec!["crate", "domains", "sales", "domain", "*"] })
        );
    }

    #[test]
    fn collects_renamed_import() {
        let source = r#"
            use crate::domains::pos::domain::Sale as PosSale;
        "#;

        let paths = parsed_located_paths(source).unwrap();

        assert!(
            paths
                .iter()
                .any(|path| { path.segments.last().map(String::as_str) == Some("Sale") })
        );
    }

    #[test]
    fn collects_extern_crate_statement() {
        let source = r#"
            extern crate serde;
        "#;

        let paths = parsed_located_paths(source).unwrap();

        assert!(paths.iter().any(|path| { path.segments == vec!["serde"] }));
    }

    #[test]
    fn collects_paths_from_expressions() {
        let source = r#"
            fn create_sale() {
                let _sale = crate::domains::sales::create();
            }
        "#;

        let paths = parsed_located_paths(source).unwrap();

        assert!(
            paths
                .iter()
                .any(|path| { path.segments == vec!["crate", "domains", "sales", "create"] })
        );
    }

    #[test]
    fn collects_paths_from_types() {
        let source = r#"
            fn process(
                sale: crate::domains::sales::domain::Sale,
            ) {
                let _: crate::domains::inventory::domain::Stock;
            }
        "#;

        let paths = parsed_located_paths(source).unwrap();

        assert!(
            paths
                .iter()
                .any(|path| { path.segments.last().is_some_and(|name| name == "Sale") })
        );

        assert!(
            paths
                .iter()
                .any(|path| { path.segments.last().is_some_and(|name| name == "Stock") })
        );
    }

    #[test]
    fn direct_collection_skips_inline_module_contents() {
        let source = r#"
            use crate::domains::pos::domain::Sale;

            mod nested {
                use crate::domains::sales::domain::Order;
            }
        "#;

        let paths = parsed_direct_located_paths(source).unwrap();

        assert_eq!(paths.len(), 1);
        assert_eq!(
            paths[0].segments,
            vec!["crate", "domains", "pos", "domain", "Sale"]
        );
    }

    #[test]
    fn recursive_collection_includes_inline_module_contents() {
        let source = r#"
            use crate::domains::pos::domain::Sale;

            mod nested {
                use crate::domains::sales::domain::Order;
            }
        "#;

        let paths = parsed_located_paths(source).unwrap();

        assert!(
            paths
                .iter()
                .any(|path| { path.segments.last().is_some_and(|name| name == "Sale") })
        );

        assert!(
            paths
                .iter()
                .any(|path| { path.segments.last().is_some_and(|name| name == "Order") })
        );
    }

    #[test]
    fn rejects_invalid_rust_syntax() {
        let source = r#"
            use crate::domains::pos::domain::;
        "#;

        assert!(parsed_located_paths(source).is_err());
    }

    #[test]
    fn direct_items_collection_skips_inline_modules() {
        let syntax = syn::parse_file(
            r#"
                use crate::domains::pos::domain::Sale;

                mod nested {
                    use crate::domains::sales::domain::Order;
                }
            "#,
        )
        .unwrap();

        let paths = direct_located_paths_from_items(&syntax.items).unwrap();

        assert_eq!(paths.len(), 1);
    }
}
