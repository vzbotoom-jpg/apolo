pub(super) mod ast_visitors;
pub(super) mod module_resolver;

// AST visitor exports.
pub(super) use ast_visitors::{LocatedPath, direct_located_paths_from_items};

// Module resolver exports.
pub(super) use module_resolver::{ResolvedModule, resolve_crate_modules};
