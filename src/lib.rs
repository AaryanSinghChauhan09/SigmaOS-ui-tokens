//! SigmaOS-ui-tokens component.
//!
//! Rust implementation of `AaryanSinghChauhan09/sigmaos-ui`: SigmaOS's UI component
//! library core — design tokens (colors/spacing/radius/typography)
//! and component definitions consumed by Quickshell/Waybar.

#![forbid(unsafe_code)]

/// A color token.
#[derive(Debug, Clone)]
pub struct ColorToken {
    /// Token name (`bg`, `fg`, `accent`, ...).
    pub name: String,
    /// Hex value.
    pub hex: String,
    /// Alpha 0-1.
    pub alpha: f32,
}

/// Design tokens for a theme.
#[derive(Debug, Clone)]
pub struct Tokens {
    /// Color tokens.
    pub colors: Vec<ColorToken>,
    /// Spacing scale (px).
    pub spacing: Vec<u32>,
    /// Border radii (px).
    pub radius: Vec<u32>,
    /// Font sizes (px).
    pub font_sizes: Vec<u32>,
    /// Font family.
    pub font_family: String,
}

impl Tokens {
    /// Get color token by name.
    pub fn color(&self, name: &str) -> Option<&ColorToken> {
        self.colors.iter().find(|c| c.name == name)
    }
    /// CSS custom properties fragment.
    pub fn css_vars(&self) -> String {
        let mut s = String::new();
        for c in &self.colors {
            s.push_str(&format!("--{}: {};\n", c.name, c.hex));
        }
        for (i, sp) in self.spacing.iter().enumerate() {
            s.push_str(&format!("--space-{}: {}px;\n", i + 1, sp));
        }
        for (i, r) in self.radius.iter().enumerate() {
            s.push_str(&format!("--radius-{}: {}px;\n", i + 1, r));
        }
        s.push_str(&format!("--font-family: {};\n", self.font_family));
        s
    }
    /// Quickshell color props.
    pub fn qs_colors(&self) -> String {
        let mut s = String::new();
        for c in &self.colors {
            s.push_str(&format!("color{}.{}: \"{}\"\n", c.name, "", c.hex));
        }
        s
    }
}

impl Default for Tokens {
    /// Default SigmaOS dark tokens.
    fn default() -> Self {
        Self {
            colors: vec![
                ColorToken {
                    name: "bg".into(),
                    hex: "#1e1e2e".into(),
                    alpha: 1.0,
                },
                ColorToken {
                    name: "fg".into(),
                    hex: "#cdd6f4".into(),
                    alpha: 1.0,
                },
                ColorToken {
                    name: "accent".into(),
                    hex: "#89b4fa".into(),
                    alpha: 1.0,
                },
                ColorToken {
                    name: "surface".into(),
                    hex: "#313244".into(),
                    alpha: 1.0,
                },
                ColorToken {
                    name: "danger".into(),
                    hex: "#f38ba8".into(),
                    alpha: 1.0,
                },
                ColorToken {
                    name: "border".into(),
                    hex: "#45475a".into(),
                    alpha: 1.0,
                },
            ],
            spacing: vec![4, 8, 12, 16, 24, 32, 48],
            radius: vec![4, 8, 12, 16],
            font_sizes: vec![11, 13, 16, 20, 24],
            font_family: "Inter".into(),
        }
    }
}

/// A UI component definition.
#[derive(Debug, Clone)]
pub struct Component {
    /// Component id.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Kind (`button`, `card`, `input`, `bar-module`, ...).
    pub kind: String,
    /// Props (token references).
    pub props: Vec<String>,
    /// Description.
    pub description: String,
}

impl Component {
    /// New component.
    pub fn new(id: impl Into<String>, name: impl Into<String>, kind: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind: kind.into(),
            props: vec![],
            description: String::new(),
        }
    }
    /// With props.
    pub fn props(mut self, props: &[&str]) -> Self {
        self.props = props.iter().map(|s| s.to_string()).collect();
        self
    }
}

/// Default SigmaOS component set.
pub fn default_components() -> Vec<Component> {
    vec![
        Component::new("button", "Button", "button").props(&["bg", "fg", "radius", "spacing"]),
        Component::new("card", "Card", "card").props(&["surface", "border", "radius", "spacing"]),
        Component::new("input", "Input", "input").props(&["bg", "fg", "border", "radius"]),
        Component::new("bar", "Bar Module", "bar-module").props(&["bg", "fg", "spacing"]),
        Component::new("menu", "Menu", "menu").props(&["surface", "border", "radius"]),
        Component::new("notification", "Notification", "notification")
            .props(&["surface", "accent", "radius"]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokens() {
        let t = Tokens::default();
        assert!(t.color("accent").is_some());
        let css = t.css_vars();
        assert!(css.contains("--accent: #89b4fa;"));
        assert!(css.contains("--space-1: 4px;"));
    }

    #[test]
    fn test_components() {
        let cs = default_components();
        assert_eq!(cs.len(), 6);
        assert!(cs.iter().any(|c| c.id == "bar"));
    }
}
