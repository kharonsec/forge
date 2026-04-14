use anyhow::Result;
use colored::*;
use std::process::Command;

pub async fn run(fix: bool) -> Result<()> {
    println!("{}", "Running Forge Doctor...".bold());

    let checks = vec![
        ("Cargo (Rust)", "cargo", vec!["--version"]),
        ("Node.js", "node", vec!["--version"]),
        ("Go", "go", vec!["version"]),
        ("Docker", "docker", vec!["--version"]),
    ];

    let mut all_good = true;

    for (name, cmd, args) in checks {
        print!("Checking {:<15} ", name);
        match Command::new(cmd).args(args).output() {
            Ok(output) if output.status.success() => {
                println!("[{}]", "OK".green());
            }
            _ => {
                println!("[{}]", "MISSING".red());
                all_good = false;
                if fix {
                    println!("  -> {} Auto-fixing {} is not fully implemented. Please install it manually.", "Fix:".yellow(), name);
                }
            }
        }
    }

    if all_good {
        println!("\n{}", "Your system is ready to forge! 🚀".green().bold());
    } else {
        println!("\n{}", "Some required tools are missing.".red());
        if !fix {
            println!("Run {} to attempt automatic installation.", "forge doctor --fix".cyan());
        }
    }

    Ok(())
}
