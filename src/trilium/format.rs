//! Loss-aware interchange with Trilium's text/html notes.

#[path = "format/css.rs"]
mod css;
#[path = "format/export.rs"]
mod export;
#[path = "format/import.rs"]
mod import;
#[path = "format/inline.rs"]
mod inline;
#[cfg(test)]
#[path = "format/tests.rs"]
mod tests;

use crate::domain::note::Doc;

/// Serialize a representable note as inert HTML.
pub fn to_html(doc: &Doc) -> Result<String, String> {
    export::write(doc)
}

/// Parse a supported HTML fragment, rejecting content that cannot be represented.
pub fn from_html(html: &str) -> Result<Doc, String> {
    import::read(html)
}
