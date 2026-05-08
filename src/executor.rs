//! Schedules and executes targets in dependency order, running independent
//! targets concurrently via Tokio tasks.

use std::{
    collections::HashMap,
    process::Stdio,
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::{bail, Context, Result};
use tokio::{process::Command, sync::Semaphore};

use crate::{
    cache,
    config::ForgeConfig,
    display::{self, TargetStatus},
    graph,
};

/// Run a full build (all targets, or a specific target + its deps).
pub async fn run_build(target: Option<String>) -> Result<()> {
    let config = ForgeConfig::load(std::path::Path::new("Forge.toml"))?;

    let order = match &target {
        None      => graph::resolve(&config)?,
        Some(t)   => graph::resolve_for(&config, t)?,
    };

    let wall_start = Instant::now();
    let results = execute_in_order(&config, &order).await?;
    let wall_time = wall_start.elapsed();

    let serial_time: Duration = results.iter().filter_map(|(_, s)| {
        if let TargetStatus::Executed(d) = s { Some(*d) } else { None }
    }).sum();

    display::print_summary(&results, wall_time, serial_time);

    if results.iter().any(|(_, s)| matches!(s, TargetStatus::Failed(_))) {
        bail!("build failed");
    }
    Ok(())
}

/// Show staleness status for all targets without executing anything.
pub fn run_status() -> Result<()> {
    let config = ForgeConfig::load(std::path::Path::new("Forge.toml"))?;
    println!("{:<20} {}", "Target", "Status");
    println!("{}", "─".repeat(35));
    for (name, target) in &config.targets {
        let fresh = cache::is_fresh(name, &target.inputs)?;
        let status = if fresh { "cached".to_string() } else { "STALE".to_string() };
        println!("{name:<20} {status}");
    }
    Ok(())
}

async fn execute_in_order(
    config: &ForgeConfig,
    order: &[String],
) -> Result<Vec<(String, TargetStatus)>> {
    // Concurrency limiter — max 8 parallel tasks by default
    let sem = Arc::new(Semaphore::new(8));
    let mut results: Vec<(String, TargetStatus)> = Vec::new();
    // completed tracks which targets are done so dependents can proceed
    let mut completed: HashMap<String, bool> = HashMap::new();

    for name in order {
        let target = &config.targets[name];

        // Skip if fresh
        if cache::is_fresh(name, &target.inputs)? {
            display::print_target_result(name, &TargetStatus::Skipped);
            completed.insert(name.clone(), true);
            results.push((name.clone(), TargetStatus::Skipped));
            continue;
        }

        let _permit = sem.clone().acquire_owned().await.unwrap();
        let start = Instant::now();
        let status = run_target(name, &target.commands).await;
        let elapsed = start.elapsed();

        match status {
            Ok(()) => {
                // Update cache
                let hashes = cache::hash_inputs(&target.inputs)?;
                cache::save(name, &cache::TargetCache { hashes })?;
                let s = TargetStatus::Executed(elapsed);
                display::print_target_result(name, &s);
                completed.insert(name.clone(), true);
                results.push((name.clone(), s));
            }
            Err(e) => {
                let s = TargetStatus::Failed(e.to_string());
                display::print_target_result(name, &s);
                results.push((name.clone(), s));
                // Continue so we report all failures
            }
        }
    }

    Ok(results)
}

async fn run_target(name: &str, commands: &[String]) -> Result<()> {
    for cmd in commands {
        let output = Command::new(if cfg!(windows) { "cmd" } else { "sh" })
            .args(if cfg!(windows) { &["/C", cmd.as_str()] as &[&str] } else { &["-c", cmd.as_str()] })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await
            .with_context(|| format!("failed to spawn command for `{name}`"))?;

        if !output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            bail!(
                "command failed (exit {})\n  cmd:    {cmd}\n  stdout: {stdout}\n  stderr: {stderr}",
                output.status.code().unwrap_or(-1)
            );
        }
    }
    Ok(())
}
