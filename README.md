# SigmaOS-ui-tokens

> ui-tokens — UI component + design token model

The design-token layer for SigmaOS desktop components: spacing scale,
radius, font families/sizes, and named UI components expressed as typed
tokens, exportable to CSS.

## Details

- **Kind:** binary + library (`sigmaos-ui-tokens`)
- **Language:** Rust
- **Maturity:** Beta — `cargo test` green
- **Depends on:** `SigmaOS-userland`
- **License:** GPL-3.0-or-later

## Build & Test

```sh
cargo build --release
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Usage

```sh
sigmaos-ui-tokens <tokens|components|spacing|get|css> [name]
sigmaos-ui-tokens --help
```

Provides the `ui-tokens`, `components`, and `spacing-scale` contracts in
`COMPONENT.toml`; `css` exports tokens as CSS custom properties.

## What's next

Hardware and runtime integration — see `COMPONENT.toml`.

## See Also

- [SigmaOS-desktop](https://github.com/AaryanSinghChauhan09/SigmaOS-desktop)
- [SigmaOS-gtk](https://github.com/AaryanSinghChauhan09/SigmaOS-gtk)

## Depends on

- [SigmaOS-userland](https://github.com/AaryanSinghChauhan09/SigmaOS-userland) — SigmaOS userland — the user-space layer of the sovereign, auditable Arch-based distribution
