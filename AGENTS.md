# AGENTS.md

## Cursor Cloud specific instructions

### Product

Single Rust CLI crate (`currency_converter`): live FX conversion via the public [Frankfurter API](https://frankfurter.dev). No local servers, databases, or Docker services.

### Toolchain

- Use **Rust stable ≥ 1.85** (Clap 4.6 pulls `edition2024` dependencies). The VM image may ship an older default; run `rustup update stable` and `rustup default stable` if `cargo build` fails on `edition2024`.
- Before any `cargo` command: `source /usr/local/cargo/env`
- System package required for HTTPS (native-tls/openssl): `libssl-dev` and `pkg-config` (Ubuntu). If the build fails with “Could not find openssl”, install those once per VM; they are not managed by Cargo.

### Commands (see `README.md` for full usage)

| Task | Command |
|------|---------|
| Release build | `cargo build --release` → `target/release/currency_converter` |
| Dev run | `cargo run -- convert 100 USD EUR` |
| Tests | `cargo test` (no in-repo unit tests today; exits 0) |
| Lint | `cargo clippy -- -D warnings` |

### E2E / smoke

Outbound HTTPS to `https://api.frankfurter.dev` is required. No API key.

```bash
./target/release/currency_converter convert 100 USD EUR
./target/release/currency_converter rates USD -t EUR,GBP
./target/release/currency_converter currencies
```

### Gotchas

- There is no `rust-toolchain.toml` in the repo; toolchain version is environment-defined.
- No pre-commit hooks or CI config in-repo; only default Git sample hooks under `.git/hooks/`.
