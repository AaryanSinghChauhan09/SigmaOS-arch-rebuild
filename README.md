# SigmaOS-arch-rebuild

SigmaOS arch-rebuild component - Arch rebuild database tool for dependency tracking.

## Features

- Dependency graph management (add, remove edges)
- Reverse dependency lookup (find dependents)
- Forward dependency lookup (find dependencies)
- Rebuild chain calculation (transitive dependents)
- Cycle detection in dependency graph
- JSON persistence at `$XDG_STATE_HOME/sigmaos/arch-rebuild.json`

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## CLI Usage

```sh
sigmaos-arch-rebuild add <from> <to>
sigmaos-arch-rebuild remove <from> <to>
sigmaos-arch-rebuild dependents <package>
sigmaos-arch-rebuild dependencies <package>
sigmaos-arch-rebuild chain <package>
sigmaos-arch-rebuild cycles
sigmaos-arch-rebuild stats
sigmaos-arch-rebuild save
sigmaos-arch-rebuild load
```

## License

GPL-3.0-or-later
