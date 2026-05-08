//! Builds a directed acyclic graph from target definitions and performs
//! topological ordering via Kahn's algorithm.

use std::collections::{HashMap, HashSet, VecDeque};

use anyhow::{bail, Result};

use crate::config::ForgeConfig;

/// A resolved, topologically sorted list of target names.
pub type BuildOrder = Vec<String>;

/// Compute the build order for all targets, detecting cycles if present.
pub fn resolve(config: &ForgeConfig) -> Result<BuildOrder> {
    let names: Vec<&str> = config.targets.keys().map(String::as_str).collect();
    topological_sort(&names, |n| {
        config.targets[n].dependencies.iter().map(String::as_str).collect()
    })
}

/// Compute the build order for a specific target and its transitive dependencies.
pub fn resolve_for(config: &ForgeConfig, target: &str) -> Result<BuildOrder> {
    let reachable = transitive_deps(config, target)?;
    let names: Vec<&str> = reachable.iter().map(String::as_str).collect();
    topological_sort(&names, |n| {
        config.targets[n].dependencies.iter().map(String::as_str).collect()
    })
}

/// Kahn's algorithm — O(V + E). Returns `Err` with the cycle path on failure.
fn topological_sort<'a, F>(nodes: &[&'a str], deps_of: F) -> Result<BuildOrder>
where
    F: Fn(&'a str) -> Vec<&'a str>,
{
    let mut in_degree: HashMap<&str, usize> = nodes.iter().map(|&n| (n, 0)).collect();

    for &node in nodes {
        for dep in deps_of(node) {
            *in_degree.entry(dep).or_insert(0) += 0; // ensure present
            // node depends on dep, so dep must come first — dep has no extra in-degree from this
        }
    }

    // in_degree here means: number of unresolved dependencies for each node
    let mut dep_count: HashMap<&str, usize> = nodes.iter().map(|&n| (n, 0)).collect();
    for &node in nodes {
        for _dep in deps_of(node) {
            *dep_count.entry(node).or_insert(0) += 1;
        }
    }

    let mut queue: VecDeque<&str> = dep_count
        .iter()
        .filter(|(_, &c)| c == 0)
        .map(|(&n, _)| n)
        .collect();

    let mut order = Vec::with_capacity(nodes.len());
    let mut remaining: HashSet<&str> = nodes.iter().copied().collect();

    // Build reverse map: dep -> nodes that depend on it
    let mut dependents: HashMap<&str, Vec<&str>> = HashMap::new();
    for &node in nodes {
        for dep in deps_of(node) {
            dependents.entry(dep).or_default().push(node);
        }
    }

    while let Some(node) = queue.pop_front() {
        order.push(node.to_owned());
        remaining.remove(node);
        if let Some(dependents_of_node) = dependents.get(node) {
            for &dependent in dependents_of_node {
                let count = dep_count.entry(dependent).or_insert(0);
                *count -= 1;
                if *count == 0 {
                    queue.push_back(dependent);
                }
            }
        }
    }

    if !remaining.is_empty() {
        let cycle = find_cycle(&remaining, &deps_of);
        bail!("dependency cycle detected: {}", cycle.join(" → "));
    }

    Ok(order)
}

/// Find and return a cycle path among the remaining (unprocessed) nodes.
fn find_cycle<'a, F>(remaining: &HashSet<&'a str>, deps_of: &F) -> Vec<String>
where
    F: Fn(&'a str) -> Vec<&'a str>,
{
    // DFS to find a back-edge among remaining nodes
    let start = *remaining.iter().next().unwrap();
    let mut path = Vec::new();
    let mut visited = HashSet::new();
    dfs_cycle(start, remaining, deps_of, &mut visited, &mut path);
    path
}

fn dfs_cycle<'a, F>(
    node: &'a str,
    remaining: &HashSet<&'a str>,
    deps_of: &F,
    visited: &mut HashSet<&'a str>,
    path: &mut Vec<String>,
) -> bool
where
    F: Fn(&'a str) -> Vec<&'a str>,
{
    visited.insert(node);
    path.push(node.to_owned());
    for dep in deps_of(node) {
        if !remaining.contains(dep) {
            continue;
        }
        if visited.contains(dep) {
            path.push(dep.to_owned());
            return true;
        }
        if dfs_cycle(dep, remaining, deps_of, visited, path) {
            return true;
        }
    }
    path.pop();
    false
}

/// Collect the transitive closure of dependencies for a target (inclusive).
fn transitive_deps(config: &ForgeConfig, root: &str) -> Result<Vec<String>> {
    let mut visited = HashSet::new();
    let mut stack = vec![root.to_owned()];
    while let Some(name) = stack.pop() {
        if visited.contains(&name) {
            continue;
        }
        let target = config.targets.get(&name).ok_or_else(|| {
            anyhow::anyhow!("unknown target `{name}`")
        })?;
        for dep in &target.dependencies {
            stack.push(dep.clone());
        }
        visited.insert(name);
    }
    Ok(visited.into_iter().collect())
}

/// Print the dependency graph to stdout as ASCII art.
pub fn print_graph() -> Result<()> {
    let config = crate::config::ForgeConfig::load(std::path::Path::new("Forge.toml"))?;
    for (name, target) in &config.targets {
        if target.dependencies.is_empty() {
            println!("{name}");
        } else {
            for dep in &target.dependencies {
                println!("{dep} → {name}");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{ForgeConfig, Target};
    use std::collections::HashMap;

    fn make_config(targets: &[(&str, &[&str])]) -> ForgeConfig {
        let map = targets
            .iter()
            .map(|(name, deps)| {
                (
                    name.to_string(),
                    Target {
                        commands: vec![],
                        inputs: vec![],
                        dependencies: deps.iter().map(|s| s.to_string()).collect(),
                    },
                )
            })
            .collect::<HashMap<_, _>>();
        ForgeConfig { targets: map }
    }

    #[test]
    fn sorts_linear_chain() {
        let cfg = make_config(&[("a", &[]), ("b", &["a"]), ("c", &["b"])]);
        let order = resolve(&cfg).unwrap();
        let a = order.iter().position(|x| x == "a").unwrap();
        let b = order.iter().position(|x| x == "b").unwrap();
        let c = order.iter().position(|x| x == "c").unwrap();
        assert!(a < b && b < c);
    }

    #[test]
    fn detects_cycle() {
        let cfg = make_config(&[("a", &["b"]), ("b", &["a"])]);
        assert!(resolve(&cfg).is_err());
    }
}
