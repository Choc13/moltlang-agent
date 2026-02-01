//! Molt Language Agent
//!
//! An AI agent designed to create, iterate on, and develop Molt -
//! a programming language optimized for AI agents.

mod agent;
mod api;
mod config;
mod design;
mod spec;

use anyhow::Result;
use clap::{Parser, Subcommand};
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Parser)]
#[command(name = "molt-agent")]
#[command(about = "AI agent for designing the Molt programming language")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Enable verbose logging
    #[arg(short, long, global = true)]
    verbose: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Start a new language design session
    Design {
        /// Focus area for this session (syntax, types, memory, concurrency, all)
        #[arg(short, long, default_value = "all")]
        focus: String,

        /// Continue from existing spec
        #[arg(short, long)]
        continue_from: Option<String>,
    },

    /// Iterate on existing language specification
    Iterate {
        /// Path to the specification to iterate on
        spec_path: String,

        /// Specific feedback or direction for iteration
        #[arg(short, long)]
        feedback: Option<String>,
    },

    /// Generate implementation artifacts (parser, AST, etc.)
    Generate {
        /// What to generate (parser, ast, lexer, all)
        #[arg(short, long, default_value = "all")]
        target: String,
    },

    /// Analyze and compare with other languages
    Research {
        /// Languages to research and compare
        #[arg(short, long, num_args = 1..)]
        languages: Vec<String>,
    },

    /// Run interactive design session
    Interactive,

    /// Show current language specification status
    Status,
}

fn init_logging(verbose: bool) {
    let filter = if verbose {
        "molt_agent=debug,info"
    } else {
        "molt_agent=info,warn"
    };

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| filter.into()))
        .with(tracing_subscriber::fmt::layer())
        .init();
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let cli = Cli::parse();
    init_logging(cli.verbose);

    info!("🧬 Molt Language Agent v{}", env!("CARGO_PKG_VERSION"));

    let config = config::Config::from_env()?;
    let mut agent = agent::MoltAgent::new(config).await?;

    match cli.command {
        Commands::Design { focus, continue_from } => {
            info!("Starting design session with focus: {}", focus);
            agent.design_session(&focus, continue_from.as_deref()).await?;
        }
        Commands::Iterate { spec_path, feedback } => {
            info!("Iterating on specification: {}", spec_path);
            agent.iterate_spec(&spec_path, feedback.as_deref()).await?;
        }
        Commands::Generate { target } => {
            info!("Generating implementation: {}", target);
            agent.generate(&target).await?;
        }
        Commands::Research { languages } => {
            info!("Researching languages: {:?}", languages);
            agent.research(&languages).await?;
        }
        Commands::Interactive => {
            info!("Starting interactive session");
            agent.interactive_session().await?;
        }
        Commands::Status => {
            agent.show_status().await?;
        }
    }

    Ok(())
}
