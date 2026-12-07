//! Integration tests for sigmaos-ui-tokens.

use sigmaos_ui_tokens::{default_components, Tokens};

#[test]
fn test_token_css() {
    let t = Tokens::default();
    let css = t.css_vars();
    assert!(css.contains("--bg:"));
    assert!(css.contains("--radius-1:"));
}
