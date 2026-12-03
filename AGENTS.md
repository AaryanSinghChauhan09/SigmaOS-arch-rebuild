# AGENTS.md — SigmaOS-rebuild-db

Machine-readable rules for AI agents working in this repository.

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- Single `main` branch; feature branches only for work needing tests,
  merged after tests pass.
- No `unsafe` code (crate has `#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Docs live in the GitHub Wiki; keep `docs/` minimal staging content.
- Follow SOLID, DRY, KISS, YAGNI; fail-fast errors; secure defaults.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.

## Current Working & Connection Status

**Status**: Stable and operational
**Purpose**: SigmaOS rebuild database for dependency tracking and rebuild chain calculation
**Interconnects with**:
- SigmaOS-pacman (dependency graph queries)
- SigmaOS-pacsearch (package reverse dependency lookup)
- SigmaOS-asp (build server integration)
- SigmaOS-makepkg (package rebuild orchestration)

## AI Agent Rules for Future Development

1. **Architecture**: Maintain dependency graph with cycle detection and transitive closure
2. **Testing**: Add integration tests with real SigmaOS package dependency trees
3. **Performance**: Optimize for large dependency graphs (100k+ packages)
4. **Security**: Validate dependency chains to prevent dependency confusion attacks
5. **Interconnectivity**: Integrate with SigmaOS-pacman for automatic rebuild planning

## Inspiration from Open Source Components

Architecture inspired by:
- SigmaOS rebuild database (dependency tracking)
- Debian BTS (Binary Transparency System)
- Nix dependency resolution (DAG-based rebuilding)
