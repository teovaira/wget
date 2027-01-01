//! Finding and rewriting the links of a style sheet.

/// Returns the links that `css` refers to.
pub fn extract_links(css: &str) -> Vec<String> {
    Vec::new()
}

/// Returns `css` with each link replaced by what `replace` gives for it; `None` keeps the link.
pub fn rewrite_links(css: &str, replace: &dyn Fn(&str) -> Option<String>) -> String {
    todo!()
}
