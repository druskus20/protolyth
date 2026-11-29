use protolyth::prelude::*;

mod cli;
mod tracing;

fn main() {
    let args = cli::parse_args();
    tracing::setup_tracing(&args);

    match args.command() {
        cli::Command::Run {} => hello_protolyth(),
    }
}
