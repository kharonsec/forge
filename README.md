# Forge - Universal Developer Toolkit

Forge is a single binary that replaces multiple tools in your developer workflow. It orchestrates dev servers, manages environments, runs scripts, and checks system health.

## Installation

### One-liner (requires Rust/Cargo)
```bash
curl -fsSL https://raw.githubusercontent.com/kharonsec/forge/master/install.sh | bash
```

### Manual
```bash
git clone https://github.com/kharonsec/forge.git
cd forge
./install.sh
```

## Commands

- `forge init <template>`: Scaffold a new project (rust-api, react-app, go-cli).
- `forge dev`: Starts a multiplexed, parallel dev server based on `forge.toml`.
- `forge env`: Manages project-specific encrypted secrets.
- `forge doctor`: Checks system health for required dependencies.
- (Stubbed) `forge db`, `forge test`, `forge deploy`, `forge ci`, `forge link`, `forge script`.

## Usage

Create a `forge.toml` in your project root:
```toml
[project]
name = "myapp"
type = "fullstack"

[dev]
services = ["api", "web"]

[dev.api]
cmd = "cargo run"
port = 8080

[dev.web]
cmd = "npm run dev"
port = 3000
```

Then run:
```bash
forge dev
```
