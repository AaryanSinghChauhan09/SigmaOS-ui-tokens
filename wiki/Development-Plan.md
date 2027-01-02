# SigmaOS-ui-tokens — Development Plan

> **Last Updated:** 2027-01-02 · **Domain:** Desktop Environment, Wayland, Display & Theming · **Maturity:** `Beta`

## 1. Current State & Contract

- **Description:** ui-tokens port — UI component + design token model
- **Language / Scope:** `Rust` (2 source files, 299 non-empty LOC, 1 test files)
- **Provides:** `ui-tokens`, `components`, `spacing-scale`
- **Depends On:** `SigmaOS-userland`
- **Test Evidence:** cargo test: ui-tokens tests pass

## 2. Open-Source OS Parity Benchmarks

External distributions are referenced strictly as engineering benchmarks; shipped `SigmaOS-ui-tokens` code and docs remain 100% SigmaOS-branded (`GPL-3.0-or-later`).

- **Fleet Domain Benchmarks:** Omarchy Hyprland UX, Sway/River, KDE Plasma, Linux Mint Cinnamon, GTK/Qt/Kvantum theming, greetd/SDDM.
- **Debian / Stable Baseline:** Debian Desktop Tasks (`tasksel`), XDG Base Directory compliance, and PipeWire + WirePlumber audio
- **Cross-Distro Inspiration:** Mint Cinnamon/XApp, Pop!_OS `COSMIC`/`pop-shell`/`hidpi-daemon`, elementary Pantheon HIG, and Bodhi `Moksha`/low-RAM ergonomics
- **Domain Engineering Rule:** Keep themes/keybindings declarative and swappable; bundle assets offline without external CDNs.

## 3. Phased Development Roadmap

### Phase 1 — Active Milestone
- Hardware and runtime integration

### Phase 2 — Open-Source OS Parity & Hardening
- Verify config schema validation and theme-swap dry-run tests.
- Ensure GTK/Qt/icon/font/cursor parity across SigmaOS distro personas.

### Phase 3 — Fleet Integration & Release Readiness
- Keep `COMPONENT.toml` (`provides`/`depends_on`) and `tools-sigmaos.sh` synced with `SigmaOS/COMPONENTS.toml`.
- Maintain AAA + FIRST unit and `tests/` CLI integration tests (including deterministic failure-path tests).
- Sync `STATUS.md`, `CHANGELOG.md`, and `wiki/` to `origin/main` and `<repo>.wiki.git`.

## 4. Verification Gate

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## 5. See Also

- [Home](Home.md)
- [README](../README.md) · [STATUS](../STATUS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [Future Plan: Linux & BSD Parity](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Future-Plan-Linux-and-BSD-Parity)
- [Competitor Parity & Gap Matrix](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Competitor-Parity-And-Gap-Matrix)
