// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS arch-rebuild - Arch rebuild database tool for dependency tracking.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RebuildError {
    EmptyPackage,
    EmptyDependent,
    CircularDependency(String),
}

impl fmt::Display for RebuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyPackage => write!(f, "package name must not be empty"),
            Self::EmptyDependent => write!(f, "dependent name must not be empty"),
            Self::CircularDependency(p) => write!(f, "circular dependency detected: {p}"),
        }
    }
}

impl std::error::Error for RebuildError {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyGraph {
    pub edges: BTreeMap<String, BTreeSet<String>>,
}

impl DependencyGraph {
    pub fn new() -> Self {
        Self {
            edges: BTreeMap::new(),
        }
    }

    pub fn add_edge(
        &mut self,
        from: impl Into<String>,
        to: impl Into<String>,
    ) -> Result<(), RebuildError> {
        let from = from.into();
        let to = to.into();
        if from.is_empty() {
            return Err(RebuildError::EmptyPackage);
        }
        if to.is_empty() {
            return Err(RebuildError::EmptyDependent);
        }
        if from == to {
            return Err(RebuildError::CircularDependency(from));
        }
        self.edges
            .entry(from.clone())
            .or_default()
            .insert(to.clone());
        Ok(())
    }

    pub fn remove_edge(&mut self, from: &str, to: &str) {
        if let Some(deps) = self.edges.get_mut(from) {
            deps.remove(to);
        }
    }

    pub fn get_dependents(&self, package: &str) -> Vec<String> {
        let mut dependents = vec![];
        for (from, deps) in &self.edges {
            if deps.contains(package) {
                dependents.push(from.clone());
            }
        }
        dependents
    }

    pub fn get_dependencies(&self, package: &str) -> BTreeSet<String> {
        self.edges.get(package).cloned().unwrap_or_default()
    }

    pub fn find_rebuild_chain(&self, package: &str) -> Vec<String> {
        let mut chain = vec![];
        let mut visited = BTreeSet::new();
        self.find_rebuild_chain_recursive(package, &mut chain, &mut visited);
        chain
    }

    fn find_rebuild_chain_recursive(
        &self,
        package: &str,
        chain: &mut Vec<String>,
        visited: &mut BTreeSet<String>,
    ) {
        if visited.contains(package) {
            return;
        }
        visited.insert(package.to_string());
        chain.push(package.to_string());
        for dependent in self.get_dependents(package) {
            self.find_rebuild_chain_recursive(&dependent, chain, visited);
        }
    }

    pub fn detect_cycles(&self) -> Vec<Vec<String>> {
        let mut cycles = vec![];
        let mut visited = BTreeSet::new();
        let mut recursion_stack = BTreeSet::new();
        let mut path = vec![];

        for node in self.edges.keys() {
            if !visited.contains(node) {
                self.detect_cycles_recursive(
                    node,
                    &mut visited,
                    &mut recursion_stack,
                    &mut path,
                    &mut cycles,
                );
            }
        }
        cycles
    }

    fn detect_cycles_recursive(
        &self,
        node: &str,
        visited: &mut BTreeSet<String>,
        recursion_stack: &mut BTreeSet<String>,
        path: &mut Vec<String>,
        cycles: &mut Vec<Vec<String>>,
    ) {
        visited.insert(node.to_string());
        recursion_stack.insert(node.to_string());
        path.push(node.to_string());

        if let Some(deps) = self.edges.get(node) {
            for dep in deps {
                if !visited.contains(dep) {
                    self.detect_cycles_recursive(dep, visited, recursion_stack, path, cycles);
                } else if recursion_stack.contains(dep) {
                    let idx = path.iter().position(|p| p == dep).unwrap();
                    cycles.push(path[idx..].to_vec());
                }
            }
        }

        path.pop();
        recursion_stack.remove(node);
    }

    pub fn stats(&self) -> (usize, usize) {
        let nodes = self.edges.len();
        let edges: usize = self.edges.values().map(|s| s.len()).sum();
        (nodes, edges)
    }
}

impl Default for DependencyGraph {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RebuildDatabase {
    pub graph: DependencyGraph,
    pub last_updated: String,
}

impl RebuildDatabase {
    pub fn new() -> Self {
        Self {
            graph: DependencyGraph::new(),
            last_updated: chrono::Utc::now().to_rfc3339(),
        }
    }

    pub fn add_dependency(
        &mut self,
        from: impl Into<String>,
        to: impl Into<String>,
    ) -> Result<(), RebuildError> {
        self.graph.add_edge(from, to)?;
        self.last_updated = chrono::Utc::now().to_rfc3339();
        Ok(())
    }

    pub fn state_path() -> PathBuf {
        if let Ok(p) = std::env::var("SIGMAOS_ARCH_REBUILD_FILE") {
            return PathBuf::from(p);
        }
        let base = std::env::var("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut p = std::env::var("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from("/tmp"));
                p.push(".local/state");
                p
            });
        base.join("sigmaos/arch-rebuild.json")
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        // Atomic write via sibling temp file + rename; owner-only mode —
        // rebuild state must not be world-writable state.
        let mut tmp = path.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
                .map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn load_from(path: &PathBuf) -> Result<Self, String> {
        if !path.exists() {
            return Ok(Self::new());
        }
        let json = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&json).map_err(|e| e.to_string())
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
}

impl Default for RebuildDatabase {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_graph() {
        let graph = DependencyGraph::new();
        assert_eq!(graph.edges.len(), 0);
    }

    #[test]
    fn test_add_edge() {
        let mut graph = DependencyGraph::new();
        graph.add_edge("a", "b").unwrap();
        assert_eq!(graph.edges.len(), 1);
    }

    #[test]
    fn test_self_dependency_rejected() {
        let mut graph = DependencyGraph::new();
        assert!(graph.add_edge("a", "a").is_err());
    }

    #[test]
    fn test_get_dependents() {
        let mut graph = DependencyGraph::new();
        graph.add_edge("a", "b").unwrap();
        graph.add_edge("c", "b").unwrap();
        let dependents = graph.get_dependents("b");
        assert_eq!(dependents.len(), 2);
    }

    #[test]
    fn test_find_rebuild_chain() {
        let mut graph = DependencyGraph::new();
        graph.add_edge("a", "b").unwrap();
        graph.add_edge("c", "a").unwrap();
        let chain = graph.find_rebuild_chain("b");
        assert!(chain.contains(&"b".to_string()));
        assert!(chain.contains(&"a".to_string()));
        assert!(chain.contains(&"c".to_string()));
    }

    #[test]
    fn test_detect_cycles() {
        let mut graph = DependencyGraph::new();
        graph.add_edge("a", "b").unwrap();
        graph.add_edge("b", "c").unwrap();
        graph.add_edge("c", "a").unwrap();
        let cycles = graph.detect_cycles();
        assert_eq!(cycles.len(), 1);
    }

    #[test]
    fn test_persistence() {
        let mut db = RebuildDatabase::new();
        db.add_dependency("a", "b").unwrap();
        let path = PathBuf::from("/tmp/test-arch-rebuild.json");
        db.save_to(&path).unwrap();
        let db2 = RebuildDatabase::load_from(&path).unwrap();
        assert_eq!(db2.graph.edges.len(), 1);
        std::fs::remove_file(path).ok();
    }
}
