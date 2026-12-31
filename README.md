# Voting Machine — VM-ENGINE v0

**Deterministic, offline-oriented vote tabulation and allocation engine.** Component 09/89 of a larger system; this README is an implementation entry point, not the normative source of algorithmic policy.

The design targets canonical JSON output, deterministic tie policy, reproducible artifacts and explicit allocation/frontier gates. The normative authority is the accompanying **Docs 1–7 and Annexes A–C**, not a prose summary in this README.

## Requirements and build

The Rust toolchain is pinned in `rust-toolchain.toml`. Use locked dependencies, and check `.cargo/config.toml` for offline configuration.

```bash
rustup show
CARGO_NET_OFFLINE=false cargo fetch --locked
cargo build --locked --offline --workspace
cargo test --locked --offline --workspace
```

## Manifest preflight

The current `vm` executable checks a local manifest, its referenced files and any supplied canonical input digests. The manifest reader expects `reg_path`, `params_path` and `ballot_tally_path`.

```bash
cargo run --locked --offline -p vm_cli -- --check-manifest --manifest path/to/manifest.json
```

Full input validation and tabulation require the remaining schema and pipeline integration. The CLI returns exit code 5 for those requests. The Annex B candidate uses `ballots_path` and still requires reconciliation with the manifest reader. The desktop backend has a separate build.

## Determinism and data integrity

- Canonical JSON is specified as UTF-8, LF line endings and sorted object keys.
- Tie-breaking follows an explicit policy. If randomization is enabled, a seeded ChaCha20 RNG is used and its seed is recorded when a randomized tie actually occurs.
- Artifact identifiers include `RES:<hash>` and `RUN:<ts>-<hash>`; frontier output may use `FR:<hash>`.
- The report renderer must not recompute canonical decisions. Displayed percentages follow Doc 7, including one-decimal formatting.

## Check artifact reproducibility

```bash
cargo test --locked --offline -p vm_pipeline --test artifact_determinism
```

This test supplies already-tabulated results, a fixed timestamp and a seed. It compares the bytes of both artifacts and checks the seed rules.

## Repository overview

| Path | Role |
| --- | --- |
| `crates/vm_core/` | Shared types and invariants |
| `crates/vm_io/` | Canonical I/O |
| `crates/vm_algo/` | Allocation and gates |
| `crates/vm_pipeline/` | State machine |
| `crates/vm_report/` | Derived reporting |
| `crates/vm_cli/` | CLI |
| `crates/vm_app/` | Optional desktop UI |
| `fixtures/annex_b/` | Normative fixture candidates |
| `schemas/` | Input and output schemas |

## Verification and authority

The [CI workflow](.github/workflows/ci.yml) checks formatting, Clippy, offline builds and tests for the six Rust packages on Linux and Windows. The root `tests/` directory contains 17 ignored skeleton tests outside the Cargo packages. Specs 1–7 and Annexes A–C define canonical decisions.

No production security guarantee or end-to-end election certification is implied by a successful local smoke test.
