pub mod blog;
pub mod docs;
pub mod meta;
pub mod recovery;
pub mod settings;

use crate::PageSpec;

/// Pages authored in Rust (or ported verbatim from a single upstream file with inline assets).
pub fn all_pages() -> Vec<PageSpec> {
    vec![
        recovery::page(),
        docs::page(),
        blog::page(),
        settings::page(),
    ]
}
