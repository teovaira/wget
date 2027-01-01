//! Finding and rewriting the links of a web page.

use crate::error::WgetError;

/// Returns the links that `html` refers to.
///
/// # Errors
///
/// Returns [`WgetError::Html`] if the page cannot be read.
pub fn extract_links(html: &str) -> Result<Vec<String>, WgetError> {
    Ok(Vec::new())
}

/// Returns `html` with each link replaced by what `replace` gives for it; `None` keeps the link.
///
/// # Errors
///
/// Returns [`WgetError::Html`] if the page cannot be rewritten.
pub fn rewrite_links(
    html: &str,
    replace: &dyn Fn(&str) -> Option<String>,
) -> Result<String, WgetError> {
    todo!()
}
