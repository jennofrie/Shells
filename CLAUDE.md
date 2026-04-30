# CLAUDE.md — Shell-Zone

## Project Overview

Shell-Zone is a multi-protocol reverse shell generator and listener written in Rust. It generates ready-to-use reverse shell payloads across multiple languages, protocols, and target operating systems for authorized penetration testing.

## Build & Run

```bash
cargo build --release          # Production build
cargo build                    # Debug build
cargo run -- <subcommand>      # Run directly
cargo test                     # Run encoder roundtrip tests
```

## Architecture

Single-binary CLI with four modules:

| File | Purpose |
|------|---------|
| `src/main.rs` | CLI entry point — clap derive subcommands, dispatch, output |
| `src/shells.rs` | Payload generators — all protocol/OS/language combinations |
| `src/encoder.rs` | Encode/decode — base64, hex, URL, raw passthrough |
| `src/listener.rs` | TCP/UDP listeners — interactive shell catch handlers |
| `src/banner.rs` | ASCII banner display |

## Key Types (main.rs)

- `ShellType` — tcp, udp, http, dns
- `TargetOS` — windows, linux, macos
- `ShellLang` — bash, python, powershell, perl, ruby, netcat, php, lua, rustlang
- `OutputFormat` — raw, base64, hex, url
- `ListenerProto` — tcp, udp

## Subcommands

- `generate` — Generate a reverse shell payload (protocol, OS, language, format, obfuscation)
- `listen` — Start a TCP or UDP listener to catch incoming shells
- `encode` — Encode or decode a payload string or file
- `list` — Display supported shell types, languages, and formats

## Adding a New Shell Language

1. Add variant to `ShellLang` enum in `main.rs`
2. Add `Display` impl for the new variant
3. Add match arms in `shells.rs` for each protocol function (`gen_tcp`, `gen_udp`, `gen_http`, `gen_dns`)
4. Update the language matrix in `print_shell_matrix()` in `main.rs`
5. If the language needs special obfuscation, add a case in `apply_obfuscation()`

## Adding a New Protocol

1. Add variant to `ShellType` enum in `main.rs`
2. Add `Display` impl
3. Create `gen_<protocol>()` function in `shells.rs`
4. Add match arm in `shells::generate()`
5. Update the shell types table in `print_shell_matrix()`

## Conventions

- Rust 2021 edition
- `clap` derive API for CLI
- All payloads are pure strings — no binary generation
- Obfuscation is opt-in via `--obfuscate` flag
- Unsupported language/OS/protocol combos return a comment explaining alternatives
- Tests live in `encoder.rs` (roundtrip encode/decode)

## Dependencies

clap 4, base64 0.22, hex 0.4, urlencoding 2, colored 2, rand 0.8, chrono 0.4

## License

MIT — Author: Jennofrie Daguil
