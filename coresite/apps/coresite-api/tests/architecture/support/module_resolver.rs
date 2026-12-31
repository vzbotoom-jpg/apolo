use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

use super::{LocatedPath, direct_located_paths_from_items};
use syn::{Attribute, Item};

/// Representasi module Rust yang berhasil ditemukan.
#[derive(Debug, Clone)]
pub(crate) struct ResolvedModule {
    /// Jalur module relatif terhadap crate root.
    ///
    /// Crate root menggunakan Vec kosong.
    pub(crate) module_path: Vec<String>,

    /// Source file yang mendefinisikan module.
    ///
    /// Inline module menggunakan source file induknya.
    pub(crate) source_file: PathBuf,

    /// Dependency langsung pada module ini.
    ///
    /// Dependency inline child module disimpan pada node
    /// child masing-masing.
    pub(crate) dependencies: Vec<LocatedPath>,

    /// Child module.
    pub(crate) children: Vec<ResolvedModule>,
}

/// Mengelola resolusi module dan source file Rust.
pub(super) struct ModuleResolver {
    crate_root: PathBuf,
    visited_files: BTreeSet<PathBuf>,
}

impl ModuleResolver {
    /// Membuat module resolver.
    pub(super) fn new(crate_root: &Path) -> Result<Self, String> {
        if !crate_root.is_file() {
            return Err(format!(
                "crate root does not exist or is not a file: {}",
                crate_root.display()
            ));
        }

        Ok(Self {
            crate_root: crate_root.to_path_buf(),
            visited_files: BTreeSet::new(),
        })
    }

    /// Memulai resolusi module dari crate root.
    ///
    /// Hasilnya berupa satu node root yang memiliki dependency
    /// langsung dan seluruh child module secara rekursif.
    pub(super) fn resolve(mut self) -> Result<Vec<ResolvedModule>, String> {
        let source = fs::read_to_string(&self.crate_root).map_err(|error| {
            format!(
                "cannot read crate root {}: {error}",
                self.crate_root.display()
            )
        })?;

        let syntax = syn::parse_file(&source).map_err(|error| {
            format!(
                "cannot parse crate root {}: {error}",
                self.crate_root.display()
            )
        })?;

        let canonical_root = self.crate_root.canonicalize().map_err(|error| {
            format!(
                "cannot canonicalize crate root {}: {error}",
                self.crate_root.display()
            )
        })?;

        self.visited_files.insert(canonical_root);

        let module_base = self
            .crate_root
            .parent()
            .ok_or_else(|| {
                format!(
                    "crate root has no parent directory: {}",
                    self.crate_root.display()
                )
            })?
            .to_path_buf();

        // Dependency langsung crate root harus ikut dikumpulkan.
        let dependencies = direct_located_paths_from_items(&syntax.items).map_err(|error| {
            format!(
                "cannot collect dependencies from crate root {}: {error}",
                self.crate_root.display()
            )
        })?;

        let children =
            self.resolve_items(&syntax.items, &[], &self.crate_root.clone(), &module_base)?;

        // Crate root menjadi node pertama pada hasil resolver.
        Ok(vec![ResolvedModule {
            module_path: Vec::new(),
            source_file: self.crate_root,
            dependencies,
            children,
        }])
    }

    /// Memproses module pada satu tingkat AST.
    fn resolve_items(
        &mut self,
        items: &[Item],
        parent_path: &[String],
        source_file: &Path,
        module_base: &Path,
    ) -> Result<Vec<ResolvedModule>, String> {
        let mut modules = Vec::new();

        for item in items {
            let Item::Mod(item_mod) = item else {
                continue;
            };

            let name = item_mod.ident.to_string();

            let mut module_path = parent_path.to_vec();
            module_path.push(name.clone());

            let (resolved_file, dependencies, children) =
                if let Some((_, inline_items)) = &item_mod.content {
                    self.resolve_inline_module(
                        inline_items,
                        &module_path,
                        source_file,
                        module_base,
                        &name,
                    )?
                } else {
                    self.resolve_external_module(item_mod, &module_path, source_file, module_base)?
                };

            modules.push(ResolvedModule {
                module_path,
                source_file: resolved_file,
                dependencies,
                children,
            });
        }

        Ok(modules)
    }

    /// Memproses inline module.
    ///
    /// Inline module tidak memiliki source file terpisah.
    /// Karena itu, source_file tetap menunjuk ke file induknya.
    fn resolve_inline_module(
        &mut self,
        items: &[Item],
        module_path: &[String],
        source_file: &Path,
        module_base: &Path,
        module_name: &str,
    ) -> Result<(PathBuf, Vec<LocatedPath>, Vec<ResolvedModule>), String> {
        let inline_base = module_base.join(module_name);

        let dependencies = direct_located_paths_from_items(items).map_err(|error| {
            format!(
                "cannot collect dependencies from inline module {} in {}: {error}",
                module_path.join("::"),
                source_file.display()
            )
        })?;

        let children = self.resolve_items(items, module_path, source_file, &inline_base)?;

        Ok((source_file.to_path_buf(), dependencies, children))
    }

    /// Memproses external module.
    fn resolve_external_module(
        &mut self,
        item_mod: &syn::ItemMod,
        module_path: &[String],
        source_file: &Path,
        module_base: &Path,
    ) -> Result<(PathBuf, Vec<LocatedPath>, Vec<ResolvedModule>), String> {
        let module_file = self.resolve_module_file(item_mod, source_file, module_base)?;

        let source = fs::read_to_string(&module_file).map_err(|error| {
            format!(
                "cannot read module {} at {}: {error}",
                module_path.join("::"),
                module_file.display()
            )
        })?;

        let syntax = syn::parse_file(&source).map_err(|error| {
            format!(
                "cannot parse module {} at {}: {error}",
                module_path.join("::"),
                module_file.display()
            )
        })?;

        let canonical_file = module_file.canonicalize().map_err(|error| {
            format!(
                "cannot canonicalize module file {}: {error}",
                module_file.display()
            )
        })?;

        // Satu source file tidak boleh direferensikan lebih
        // dari sekali dalam satu crate module tree.
        if !self.visited_files.insert(canonical_file) {
            return Err(format!(
                "module source file is referenced more than once: \
                 module {} at {}",
                module_path.join("::"),
                module_file.display()
            ));
        }

        let dependencies = direct_located_paths_from_items(&syntax.items).map_err(|error| {
            format!(
                "cannot collect dependencies from module {} at {}: {error}",
                module_path.join("::"),
                module_file.display()
            )
        })?;

        let child_base = Self::child_module_base(&module_file);

        let children = self.resolve_items(&syntax.items, module_path, &module_file, &child_base)?;

        Ok((module_file, dependencies, children))
    }

    /// Menentukan lokasi source file sebuah external module.
    fn resolve_module_file(
        &self,
        item_mod: &syn::ItemMod,
        source_file: &Path,
        module_base: &Path,
    ) -> Result<PathBuf, String> {
        if let Some(path) = Self::path_attribute(&item_mod.attrs)? {
            let candidate = module_base.join(path);

            if !candidate.is_file() {
                return Err(format!(
                    "module {} declared in {} has #[path] \
                     pointing to a missing file: {}",
                    item_mod.ident,
                    source_file.display(),
                    candidate.display()
                ));
            }

            return Ok(candidate);
        }

        let name = item_mod.ident.to_string();

        let flat_candidate = module_base.join(format!("{name}.rs"));
        let directory_candidate = module_base.join(&name).join("mod.rs");

        match (flat_candidate.is_file(), directory_candidate.is_file()) {
            (true, false) => Ok(flat_candidate),

            (false, true) => Ok(directory_candidate),

            (true, true) => Err(format!(
                "ambiguous module {} declared in {}: \
                 both {} and {} exist",
                name,
                source_file.display(),
                flat_candidate.display(),
                directory_candidate.display()
            )),

            (false, false) => Err(format!(
                "module {} declared in {} has no source file; \
                 expected {} or {}",
                name,
                source_file.display(),
                flat_candidate.display(),
                directory_candidate.display()
            )),
        }
    }

    /// Membaca dan memvalidasi atribut #[path].
    fn path_attribute(attrs: &[Attribute]) -> Result<Option<PathBuf>, String> {
        let mut result: Option<PathBuf> = None;

        for attr in attrs {
            if !attr.path().is_ident("path") {
                continue;
            }

            if result.is_some() {
                return Err("module has multiple #[path] attributes".to_owned());
            }

            let syn::Meta::NameValue(name_value) = &attr.meta else {
                return Err("invalid #[path] attribute: expected #[path = \"...\"]".to_owned());
            };

            let syn::Expr::Lit(expression) = &name_value.value else {
                return Err("invalid #[path] attribute: expected a string literal".to_owned());
            };

            let syn::Lit::Str(value) = &expression.lit else {
                return Err("invalid #[path] attribute: expected a string literal".to_owned());
            };

            let path = value.value();

            if path.trim().is_empty() {
                return Err("invalid #[path] attribute: path cannot be empty".to_owned());
            }

            result = Some(PathBuf::from(path));
        }

        Ok(result)
    }

    /// Menentukan direktori dasar untuk child module.
    ///
    /// foo.rs     -> parent/foo/
    /// foo/mod.rs -> parent/foo/
    fn child_module_base(source_file: &Path) -> PathBuf {
        let parent = source_file.parent().unwrap_or_else(|| Path::new("."));

        if source_file.file_name().is_some_and(|name| name == "mod.rs") {
            parent.to_path_buf()
        } else {
            let stem = source_file.file_stem().unwrap_or_default();
            parent.join(stem)
        }
    }
}

/// Entry point untuk menjalankan module resolver.
pub(crate) fn resolve_crate_modules(crate_root: &Path) -> Result<Vec<ResolvedModule>, String> {
    ModuleResolver::new(crate_root)?.resolve()
}
