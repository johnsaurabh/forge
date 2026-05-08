//! Terminal output: live progress indicators and the final build summary table.

use std::time::Duration;

use colored::Colorize;

/// Status of a single target after a build run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TargetStatus {
    Executed(Duration),
    Skipped,
    Failed(String),
}

/// Print a single target result line.
pub fn print_target_result(name: &str, status: &TargetStatus) {
    match status {
        TargetStatus::Executed(d) => {
            println!("  {} {}  [{:.0}ms]", "✓".green(), name, d.as_millis());
        }
        TargetStatus::Skipped => {
            println!("  {} {}  [cached]", "✓".cyan(), name);
        }
        TargetStatus::Failed(msg) => {
            println!("  {} {}  {}", "✗".red(), name, msg.red());
        }
    }
}

/// Print the build summary table.
pub fn print_summary(results: &[(String, TargetStatus)], wall_time: Duration, serial_time: Duration) {
    let total    = results.len();
    let executed = results.iter().filter(|(_, s)| matches!(s, TargetStatus::Executed(_))).count();
    let skipped  = results.iter().filter(|(_, s)| matches!(s, TargetStatus::Skipped)).count();
    let failed   = results.iter().filter(|(_, s)| matches!(s, TargetStatus::Failed(_))).count();

    let speedup = if wall_time.as_millis() > 0 {
        serial_time.as_millis() as f64 / wall_time.as_millis() as f64
    } else {
        1.0
    };

    println!();
    println!("  {}", "Build Summary".bold());
    println!("  {}", "─".repeat(50));
    println!(
        "  Total {:>4}   Executed {:>4}   Skipped {:>4}   Failed {:>4}",
        total, executed, skipped, failed
    );
    println!("  Wall time  {}ms", wall_time.as_millis());
    if executed > 1 {
        println!("  Speedup    {speedup:.2}×");
    }
    if failed > 0 {
        println!();
        println!("  {} {failed} target(s) failed.", "✗".red());
    }
}
