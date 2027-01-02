#![forbid(unsafe_code)]

//! SigmaOS-ui-tokens — design-token CLI.
//!
//! Commands:
//!   tokens [file]        token file or built-in defaults
//!   css [file]           emit CSS custom properties
//!   qs [file]            emit Quickshell color props
//!   get <name> [file]    single color token
//!   components           list default component definitions
//!
//! Token file format (line-based, # comments):
//!   color.<name>=#rrggbb   spacing=4,8,12   radius=4,8   font=Inter
//!   font-size=11,13,16

use sigmaos_ui_tokens::{default_components, ColorToken, Tokens};
use std::process::ExitCode;

fn load(path: Option<&String>) -> Result<Tokens, String> {
    let Some(p) = path else {
        return Ok(Tokens::default());
    };
    let text = std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))?;
    let mut t = Tokens::default();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = match line.find(" #") {
            Some(i) => &line[..i],
            None => line,
        }
        .trim();
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let (k, v) = (k.trim(), v.trim());
        if let Some(name) = k.strip_prefix("color.") {
            t.colors.retain(|c| c.name != name);
            t.colors.push(ColorToken {
                name: name.into(),
                hex: v.into(),
                alpha: 1.0,
            });
        } else {
            let nums: Vec<u32> = v.split(',').filter_map(|s| s.trim().parse().ok()).collect();
            match k {
                "spacing" => t.spacing = nums,
                "radius" => t.radius = nums,
                "font-size" | "font_sizes" => t.font_sizes = nums,
                "font" | "font-family" => t.font_family = v.into(),
                _ => {}
            }
        }
    }
    Ok(t)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: ui-tokens tokens|css|qs|get|components [file] [name]");
        return ExitCode::from(2);
    }
    let fail = |e: String| {
        eprintln!("error: {e}");
        ExitCode::FAILURE
    };
    let file = args
        .iter()
        .skip(1)
        .find(|s| s.contains('/') || s.ends_with(".txt") || s.ends_with(".tokens"));
    match args[0].as_str() {
        "tokens" => match load(file) {
            Ok(t) => {
                for c in &t.colors {
                    println!("color.{:<12} {}", c.name, c.hex);
                }
                println!(
                    "spacing   {}",
                    t.spacing
                        .iter()
                        .map(u32::to_string)
                        .collect::<Vec<_>>()
                        .join(",")
                );
                println!(
                    "radius    {}",
                    t.radius
                        .iter()
                        .map(u32::to_string)
                        .collect::<Vec<_>>()
                        .join(",")
                );
                println!("font      {}", t.font_family);
                ExitCode::SUCCESS
            }
            Err(e) => fail(e),
        },
        "css" => match load(file) {
            Ok(t) => {
                print!("{}", t.css_vars());
                ExitCode::SUCCESS
            }
            Err(e) => fail(e),
        },
        "qs" => match load(file) {
            Ok(t) => {
                print!("{}", t.qs_colors());
                ExitCode::SUCCESS
            }
            Err(e) => fail(e),
        },
        "get" => {
            let Some(name) = args.get(1) else {
                return ExitCode::from(2);
            };
            match load(file) {
                Ok(t) => match t.color(name) {
                    Some(c) => {
                        println!("{} {} (alpha {})", c.name, c.hex, c.alpha);
                        ExitCode::SUCCESS
                    }
                    None => fail(format!("no color token '{name}'")),
                },
                Err(e) => fail(e),
            }
        }
        "components" => {
            for c in default_components() {
                println!("{:<14} {:<10} props={}", c.id, c.kind, c.props.join(","));
            }
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown command: {}", args[0]);
            ExitCode::from(2)
        }
    }
}
