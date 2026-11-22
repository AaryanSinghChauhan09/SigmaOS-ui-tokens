//! omarchy-ui — UI design tokens + components CLI.

use sigmaos_omarchy_ui::{Tokens, default_components};

fn main() {
    let t = Tokens::default();
    print!("{}", t.css_vars());
    for c in default_components() {
        println!("{}: {} ({})", c.id, c.name, c.kind);
    }
}
