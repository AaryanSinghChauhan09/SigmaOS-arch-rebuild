# SigmaOS-rebuild-db

SigmaOS rebuild-db component - SigmaOS rebuild database tool for dependency tracking.

## Features

- Dependency graph management (add, remove edges)
- Reverse dependency lookup (find dependents)
- Forward dependency lookup (find dependencies)
- Rebuild chain calculation (transitive dependents)
- Cycle detection in dependency graph
- JSON persistence at `$XDG_STATE_HOME/sigmaos/rebuild-db.json`

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## CLI Usage

```sh
sigmaos-rebuild-db add <from> <to>
sigmaos-rebuild-db remove <from> <to>
sigmaos-rebuild-db dependents <package>
sigmaos-rebuild-db dependencies <package>
sigmaos-rebuild-db chain <package>
sigmaos-rebuild-db cycles
sigmaos-rebuild-db stats
sigmaos-rebuild-db save
sigmaos-rebuild-db load
```

## License

GPL-3.0-or-later
