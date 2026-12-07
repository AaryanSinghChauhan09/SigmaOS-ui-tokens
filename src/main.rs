//! ui-tokens — UI design tokens + components CLI.

use sigmaos_ui_tokens::{default_components, Tokens};

fn main() {
    let t = Tokens::default();
    print!("{}", t.css_vars());
    for c in default_components() {
        println!("{}: {} ({})", c.id, c.name, c.kind);
    }
}
