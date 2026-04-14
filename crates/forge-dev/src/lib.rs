use anyhow::{Context, Result};
use colored::*;
use forge_core::load_config;
use std::collections::HashMap;
use tokio::process::Command;
use tokio::signal;
use tokio::sync::broadcast;
use tokio::io::{AsyncBufReadExt, BufReader};
use std::process::Stdio;

pub async fn run() -> Result<()> {
    let config = load_config().context("Failed to load forge.toml")?;

    let dev_config = match config.dev {
        Some(dev) => dev,
        None => {
            println!("{}", "No [dev] configuration found in forge.toml.".yellow());
            return Ok(());
        }
    };

    println!("{}", "Starting Forge Dev Server...".green().bold());

    let (shutdown_tx, _) = broadcast::channel(1);
    let mut handles = vec![];

    let colors = vec!["cyan", "magenta", "yellow", "blue", "green"];

    let mut color_idx = 0;
    for (name, service) in dev_config.services_map {
        let mut parts = service.cmd.split_whitespace();
        let program = parts.next().unwrap_or("echo");
        let args: Vec<&str> = parts.collect();

        let mut cmd = Command::new(program);
        cmd.args(args);
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());

        if let Some(env) = service.env {
            cmd.envs(env);
        }

        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                println!("{} Failed to start service '{}': {}", "[ERROR]".red(), name, e);
                continue;
            }
        };

        let stdout = child.stdout.take().unwrap();
        let stderr = child.stderr.take().unwrap();

        let color = colors[color_idx % colors.len()];
        color_idx += 1;

        let name_clone1 = name.clone();
        let name_clone2 = name.clone();
        let color_clone1 = color.to_string();
        let color_clone2 = color.to_string();

        let mut rx = shutdown_tx.subscribe();

        // Stdout reader
        let h1 = tokio::spawn(async move {
            let mut reader = BufReader::new(stdout).lines();
            loop {
                tokio::select! {
                    Ok(Some(line)) = reader.next_line() => {
                        println!("{} | {}", name_clone1.color(color_clone1.as_str()).bold(), line);
                    }
                    _ = rx.recv() => break,
                    else => break,
                }
            }
        });

        let mut rx2 = shutdown_tx.subscribe();
        // Stderr reader
        let h2 = tokio::spawn(async move {
            let mut reader = BufReader::new(stderr).lines();
            loop {
                tokio::select! {
                    Ok(Some(line)) = reader.next_line() => {
                        println!("{} | {}", name_clone2.color(color_clone2.as_str()).bold(), line.red());
                    }
                    _ = rx2.recv() => break,
                    else => break,
                }
            }
        });

        let mut rx3 = shutdown_tx.subscribe();
        // Process waiter
        let h3 = tokio::spawn(async move {
            tokio::select! {
                status = child.wait() => {
                    let msg = format!("Service '{}' exited with status {:?}", name, status);
                    println!("{}", msg.yellow());
                }
                _ = rx3.recv() => {
                    let _ = child.kill().await;
                }
            }
        });

        handles.push(h1);
        handles.push(h2);
        handles.push(h3);
    }

    // Wait for Ctrl+C
    signal::ctrl_c().await?;
    println!("\n{}", "Shutting down services...".red().bold());
    let _ = shutdown_tx.send(());

    for handle in handles {
        let _ = handle.await;
    }

    println!("{}", "Goodbye!".green());
    Ok(())
}
