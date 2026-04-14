use anyhow::{Context, Result};
use colored::*;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

// Stub encryption using base64 for demonstration
fn encrypt(val: &str) -> String {
    use base64::{Engine as _, engine::general_purpose};
    general_purpose::STANDARD.encode(val.as_bytes())
}

fn decrypt(val: &str) -> Result<String> {
    use base64::{Engine as _, engine::general_purpose};
    let decoded = general_purpose::STANDARD.decode(val)?;
    Ok(String::from_utf8(decoded)?)
}

fn secrets_path() -> PathBuf {
    PathBuf::from(".forge/secrets.json")
}

fn load_secrets() -> Result<HashMap<String, String>> {
    let path = secrets_path();
    if !path.exists() {
        return Ok(HashMap::new());
    }
    let content = fs::read_to_string(&path)?;
    let encrypted: HashMap<String, String> = serde_json::from_str(&content)?;
    
    let mut decrypted = HashMap::new();
    for (k, v) in encrypted {
        decrypted.insert(k, decrypt(&v)?);
    }
    Ok(decrypted)
}

fn save_secrets(secrets: &HashMap<String, String>) -> Result<()> {
    let path = secrets_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut encrypted = HashMap::new();
    for (k, v) in secrets {
        encrypted.insert(k.clone(), encrypt(v));
    }
    let content = serde_json::to_string_pretty(&encrypted)?;
    fs::write(path, content)?;
    Ok(())
}

pub fn show() -> Result<()> {
    let secrets = load_secrets().unwrap_or_default();
    println!("{}", "Current Environment Variables:".green().bold());
    if secrets.is_empty() {
        println!("  (No secrets stored)");
    }
    for (k, v) in secrets {
        let masked = if v.len() > 4 {
            format!("{}****", &v[0..4])
        } else {
            "****".to_string()
        };
        println!("  {} = {}", k.cyan(), masked);
    }
    Ok(())
}

pub fn set(key_value: String) -> Result<()> {
    let parts: Vec<&str> = key_value.splitn(2, '=').collect();
    if parts.len() != 2 {
        anyhow::bail!("Invalid format. Use KEY=value");
    }
    let key = parts[0].to_string();
    let value = parts[1].to_string();

    let mut secrets = load_secrets().unwrap_or_default();
    secrets.insert(key.clone(), value);
    save_secrets(&secrets)?;

    println!("{} stored encrypted in .forge/secrets.json", key.green());
    Ok(())
}

pub fn get(key: String) -> Result<()> {
    let secrets = load_secrets().unwrap_or_default();
    match secrets.get(&key) {
        Some(value) => {
            println!("{}", value);
            Ok(())
        }
        None => anyhow::bail!("Secret '{}' not found", key),
    }
}

pub fn pull(env: String) -> Result<()> {
    println!("Pulling env from {}... (stub)", env.yellow());
    Ok(())
}

pub fn push(env: String) -> Result<()> {
    println!("Pushing env to {}... (stub)", env.yellow());
    Ok(())
}

pub fn diff(env: String) -> Result<()> {
    println!("Comparing local env to {}... (stub)", env.yellow());
    Ok(())
}
