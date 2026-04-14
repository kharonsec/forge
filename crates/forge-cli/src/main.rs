use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "forge", about = "Universal Developer Toolkit", version = "0.1.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initializes any project type from templates
    Init {
        /// Type of project (e.g., rust-api, react-app, go-cli)
        template: String,
    },
    /// Universal dev server orchestrator
    Dev,
    /// Database toolkit
    Db,
    /// Smart test runner
    Test,
    /// Deployment manager
    Deploy,
    /// Secrets and environment manager
    Env {
        #[command(subcommand)]
        action: Option<EnvCommands>,
    },
    /// Local CI runner
    Ci,
    /// Monorepo linker
    Link,
    /// System health checker
    Doctor {
        /// Auto-fix issues
        #[arg(long)]
        fix: bool,
    },
    /// Universal script runner
    Script,
}

#[derive(Subcommand)]
enum EnvCommands {
    Set { key_value: String },
    Get { key: String },
    Pull { env: String },
    Push { env: String },
    Diff { env: String },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init { template } => forge_init::run(template).await?,
        Commands::Dev => forge_dev::run().await?,
        Commands::Db => forge_db::run()?,
        Commands::Test => forge_test::run()?,
        Commands::Deploy => forge_deploy::run()?,
        Commands::Env { action } => {
            match action {
                Some(EnvCommands::Set { key_value }) => forge_env::set(key_value)?,
                Some(EnvCommands::Get { key }) => forge_env::get(key)?,
                Some(EnvCommands::Pull { env }) => forge_env::pull(env)?,
                Some(EnvCommands::Push { env }) => forge_env::push(env)?,
                Some(EnvCommands::Diff { env }) => forge_env::diff(env)?,
                None => forge_env::show()?,
            }
        }
        Commands::Ci => forge_ci::run()?,
        Commands::Link => forge_link::run()?,
        Commands::Doctor { fix } => forge_doctor::run(fix).await?,
        Commands::Script => forge_script::run()?,
    }

    Ok(())
}
