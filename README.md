# Salvage
Open-source deterministic cluster orchestrator, I3C/CAN-FD telemetry daemon, and headless node supervisor in Rust for heterogeneous salvaged hardware and multi-decade compute towers.

The contract guide is [CONTRACT_NOTE.md](CONTRACT_NOTE.md).

Run `cargo run -p salvage-demo -- 7` for the small fixed-seed tower.

## Workspace

- `salvage-core`: shared node, state, and telemetry types.
- `salvage-probe`: Linux hardware discovery and SQLite fingerprint storage.
- `salvage-spy`, `salvage-tui`, `salvage-node`: component scaffolds.

Run `cargo run -p salvage-probe -- [database-path]` on Linux to collect and
store the local fingerprint. The database defaults to `salvage.db`; each run
replaces the fingerprint and thermal readings for the same hostname. The probe
uses `lscpu` when available, falls back to `uname` for architecture, and reads
thermal zones from `/sys/class/thermal`.

The core state model allows startup from Cold through RailEnergized and Booting
to Ready, and transitions between Ready and ThermalThrottle. Active states may
transition to Cold or Quarantined; recovery from Quarantined requires Cold.

Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`,
and `cargo test --workspace --locked` to perform the CI checks.
