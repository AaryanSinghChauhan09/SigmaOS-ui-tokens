//! Integration tests for sigmaos-omarchy-ui.

use sigmaos_omarchy_ui::{Tokens, default_components};

#[test]
fn test_token_css() {
    let t = Tokens::default();
    let css = t.css_vars();
    assert!(css.contains("--bg:"));
    assert!(css.contains("--radius-1:"));
}
