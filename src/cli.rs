use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "protolyth")]
#[command(about = "Gives way to way cooler things", long_about = None)]
pub struct Args {
    #[command(subcommand)]
    command: Command,

    /// Increase verbosity level (-v for Info, -vv for Debug, -vvv for Trace)
    #[arg(short = 'v',  action = clap::ArgAction::Count, global = true)]
    verbosity: u8,
}

impl Args {
    pub fn command(&self) -> &Command {
        &self.command
    }

    pub fn log_level(&self) -> tracing::Level {
        match self.verbosity {
            0 => tracing::Level::WARN,
            1 => tracing::Level::INFO,
            2 => tracing::Level::DEBUG,
            _ => tracing::Level::TRACE,
        }
    }
}

#[derive(Subcommand, Clone, Debug)]
pub enum Command {
    #[command(about = "Run")]
    Run {},
}

pub fn parse_args() -> Args {
    Args::parse()
}
