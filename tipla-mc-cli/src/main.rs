use clap::{Command, command};
use tipla_mc_core::runtime::{ServerRuntime, paper::PaperRuntime};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
    let cmd = command!()
        .propagate_version(true)
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(Command::new("install_java").about("Install the required java version"))
        .subcommand(Command::new("check_java").about("Check if java is avalaible"));
    let matches = cmd.get_matches();
    match matches.subcommand() {
        Some(("install_java", _)) => {
            PaperRuntime::install_java().await?;
        }
        Some(("check_java", _)) => {
            let ok = PaperRuntime::check_java();
            println!("{ok}");
        }
        _ => {}
    }
    Ok(())
}
