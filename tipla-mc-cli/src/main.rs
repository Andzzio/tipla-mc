use clap::{Arg, Command, command, value_parser};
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
        .subcommand(
            Command::new("java")
                .about("Manage java")
                .subcommand_required(true)
                .subcommand(
                    Command::new("install")
                        .about("Install the required java version")
                        .arg(Arg::new("java_version").value_parser(value_parser!(u32))),
                )
                .subcommand(Command::new("check").about("Check if java is avalaible")),
        )
        .subcommand(
            Command::new("paper")
                .about("Manage Paper")
                .subcommand_required(true)
                .subcommand(Command::new("install").about("Install new paper instance")),
        );
    let matches = cmd.get_matches();
    match matches.subcommand() {
        Some(("java", sub_matches)) => match sub_matches.subcommand() {
            Some(("install", sub_matches)) => {
                let mut version = 25;
                if let Some(input_version) = sub_matches.get_one::<u32>("java_version") {
                    version = *input_version;
                }
                PaperRuntime::install_java(version).await?;
            }
            Some(("check", _)) => {
                let ok = PaperRuntime::check_java();
                println!("{ok}");
            }
            _ => {}
        },
        Some(("paper", sub_matches)) => match sub_matches.subcommand() {
            Some(("install", _)) => {
                PaperRuntime::install_paper().await?;
            }
            None => {}
            _ => {}
        },
        _ => {}
    }
    Ok(())
}
