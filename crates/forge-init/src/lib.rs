use anyhow::{Context, Result};
use console::Term;
use indicatif::{ProgressBar, ProgressStyle};
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

pub async fn run(template: String) -> Result<()> {
    let term = Term::stdout();
    let current_dir = std::env::current_dir()?;
    let is_empty = fs::read_dir(&current_dir)?.next().is_none();

    let mut target_dir = current_dir.clone();

    if !is_empty {
        term.write_line("Directory is not empty. Create a subdirectory? (y/N)")?;
        let char = term.read_char()?;
        if char == 'y' || char == 'Y' {
            term.write_line("Enter project name: ")?;
            let name = term.read_line()?;
            target_dir = current_dir.join(name.trim());
            fs::create_dir_all(&target_dir)?;
        } else {
            term.write_line("Aborting initialization.")?;
            return Ok(());
        }
    }

    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ ")
            .template("{spinner:.green} {msg}")?,
    );
    pb.set_message(format!("Initializing {} template...", template));
    pb.enable_steady_tick(Duration::from_millis(100));

    // Simulate work
    tokio::time::sleep(Duration::from_secs(1)).await;

    match template.as_str() {
        "rust-api" => generate_rust_api(&target_dir)?,
        "react-app" => generate_react_app(&target_dir)?,
        "go-cli" => generate_go_cli(&target_dir)?,
        _ => {
            pb.finish_with_message(format!("Unknown template: {}", template));
            anyhow::bail!("Unsupported template");
        }
    }

    pb.finish_with_message("Initialization complete! 🎉");

    Ok(())
}

fn generate_rust_api(target: &PathBuf) -> Result<()> {
    fs::write(
        target.join("Cargo.toml"),
        r#"[package]
name = "rust-api"
version = "0.1.0"
edition = "2021"

[dependencies]
axum = "0.6"
tokio = { version = "1", features = ["full"] }
"#,
    )?;

    fs::create_dir_all(target.join("src"))?;
    fs::write(
        target.join("src/main.rs"),
        r#"use axum::{routing::get, Router};

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(|| async { "Hello, Forge!" }));
    axum::Server::bind(&"0.0.0.0:3000".parse().unwrap())
        .serve(app.into_make_service())
        .await
        .unwrap();
}
"#,
    )?;

    fs::write(
        target.join("Dockerfile"),
        r#"FROM rust:1.70
WORKDIR /app
COPY . .
RUN cargo build --release
CMD ["./target/release/rust-api"]
"#,
    )?;

    fs::write(
        target.join("forge.toml"),
        r#"[project]
name = "rust-api"
type = "rust"

[dev]
services = ["api"]

[dev.api]
cmd = "cargo run"
port = 3000
"#,
    )?;

    Ok(())
}

fn generate_react_app(target: &PathBuf) -> Result<()> {
    fs::write(
        target.join("package.json"),
        r#"{
  "name": "react-app",
  "version": "1.0.0",
  "scripts": {
    "dev": "vite",
    "build": "vite build"
  }
}
"#,
    )?;
    Ok(())
}

fn generate_go_cli(target: &PathBuf) -> Result<()> {
    fs::write(target.join("go.mod"), "module go-cli\n\ngo 1.20\n")?;
    fs::write(
        target.join("main.go"),
        r#"package main
import "fmt"
func main() {
    fmt.Println("Hello, Forge!")
}
"#,
    )?;
    Ok(())
}
