// SPDX-License-Identifier: GPL-3.0-or-later
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: sigmaos-arch-rebuild <command>");
        eprintln!("commands: add remove dependents dependencies chain cycles stats save load");
        return Ok(());
    }

    let mut db = sigmaos_arch_rebuild::RebuildDatabase::new();

    match args[0].as_str() {
        "add" => {
            if args.len() != 3 {
                return Err("usage: sigmaos-arch-rebuild add <from> <to>".into());
            }
            db.add_dependency(&args[1], &args[2])?;
            println!("dependency added: {} -> {}", args[1], args[2]);
        }
        "remove" => {
            if args.len() != 3 {
                return Err("usage: sigmaos-arch-rebuild remove <from> <to>".into());
            }
            db.graph.remove_edge(&args[1], &args[2]);
            println!("dependency removed: {} -> {}", args[1], args[2]);
        }
        "dependents" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-arch-rebuild dependents <package>".into());
            }
            let deps = db.graph.get_dependents(&args[1]);
            for d in &deps {
                println!("{}", d);
            }
            println!("found {} dependents", deps.len());
        }
        "dependencies" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-arch-rebuild dependencies <package>".into());
            }
            let deps = db.graph.get_dependencies(&args[1]);
            for d in &deps {
                println!("{}", d);
            }
            println!("found {} dependencies", deps.len());
        }
        "chain" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-arch-rebuild chain <package>".into());
            }
            let chain = db.graph.find_rebuild_chain(&args[1]);
            for pkg in &chain {
                println!("{}", pkg);
            }
            println!("rebuild chain length: {}", chain.len());
        }
        "cycles" => {
            let cycles = db.graph.detect_cycles();
            if cycles.is_empty() {
                println!("no cycles detected");
            } else {
                for (i, cycle) in cycles.iter().enumerate() {
                    println!("cycle {}: {}", i + 1, cycle.join(" -> "));
                }
            }
        }
        "stats" => {
            let (nodes, edges) = db.graph.stats();
            println!("nodes: {}, edges: {}", nodes, edges);
        }
        "save" => {
            let path = sigmaos_arch_rebuild::RebuildDatabase::state_path();
            db.save_to(&path)?;
            println!("database saved to {}", path.display());
        }
        "load" => {
            let path = sigmaos_arch_rebuild::RebuildDatabase::state_path();
            db = sigmaos_arch_rebuild::RebuildDatabase::load_from(&path)?;
            let (nodes, edges) = db.graph.stats();
            println!(
                "database loaded from {} ({} nodes, {} edges)",
                path.display(),
                nodes,
                edges
            );
        }
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }

    Ok(())
}
