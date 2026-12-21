use std::{env, io, process};

use clap::{CommandFactory as _, Parser, Subcommand};
use clap_complete::{Generator, Shell};

use self::{
    analyze_board_features::AnalyzeBoardFeaturesArg, analyze_censoring::AnalyzeCensoringArg,
    generate_boards::GenerateBoardsArg, train_ai::TrainAiArg,
};
use crate::command::{
    play::{AutoPlayArg, ManualPlayArg},
    replay::ReplayArg,
};

mod analyze_board_features;
mod analyze_censoring;
mod generate_boards;
mod play;
mod replay;
mod train_ai;

#[derive(Debug, Clone, Parser)]
#[command(name = env!("CARGO_BIN_NAME"), author, version, about, long_about = None)]
pub struct CommandArgs {
    /// What mode to run the program in
    #[command(subcommand)]
    mode: Option<Mode>,
}

#[derive(Debug, Clone, Subcommand)]
enum Mode {
    #[command(name = "play")]
    ManualPlay(#[clap(flatten)] ManualPlayArg),
    #[command(name = "auto-play")]
    AutoPlay(#[clap(flatten)] AutoPlayArg),
    Replay(#[clap(flatten)] ReplayArg),
    /// Train AI using genetic algorithm
    TrainAi(#[clap(flatten)] TrainAiArg),
    /// Generate boards for training data
    GenerateBoards(#[clap(flatten)] GenerateBoardsArg),
    /// Analyze board features with TUI
    AnalyzeBoardFeatures(#[clap(flatten)] AnalyzeBoardFeaturesArg),
    /// Analyze censoring in board data
    AnalyzeCensoring(#[clap(flatten)] AnalyzeCensoringArg),
}

pub fn run() -> anyhow::Result<()> {
    let bin_name = env!("CARGO_BIN_NAME");
    let env_prefix = bin_name.to_uppercase().replace('-', "_");
    if let Ok(shell) = env::var(format!("{env_prefix}_COMPLETE")) {
        print_completion(bin_name, &shell);
        process::exit(0);
    }
    if let Ok(output_dir) = env::var(format!("{env_prefix}_GENERATE_MAN_TO")) {
        generate_man(&output_dir);
        process::exit(0);
    }

    let args = CommandArgs::parse();
    match args
        .mode
        .unwrap_or(Mode::ManualPlay(ManualPlayArg::default()))
    {
        Mode::ManualPlay(arg) => play::run_manual(&arg)?,
        Mode::AutoPlay(arg) => play::run_auto(&arg)?,
        Mode::Replay(arg) => replay::run(&arg)?,
        Mode::TrainAi(arg) => train_ai::run(&arg)?,
        Mode::GenerateBoards(arg) => generate_boards::run(&arg)?,
        Mode::AnalyzeBoardFeatures(arg) => analyze_board_features::run(&arg)?,
        Mode::AnalyzeCensoring(arg) => analyze_censoring::run(&arg)?,
    }
    Ok(())
}

fn print_completion(bin_name: &str, shell: &str) {
    fn print<G>(bin_name: &str, g: G)
    where
        G: Generator,
    {
        clap_complete::generate(g, &mut CommandArgs::command(), bin_name, &mut io::stdout());
    }
    match shell {
        "bash" => print(bin_name, Shell::Bash),
        "elvish" => print(bin_name, Shell::Elvish),
        "fish" => print(bin_name, Shell::Fish),
        "powershell" => print(bin_name, Shell::PowerShell),
        "zsh" => print(bin_name, Shell::Zsh),
        "nushell" => print(bin_name, clap_complete_nushell::Nushell),
        _ => panic!(
            "error: unknown shell `{shell}`, expected one of `bash`, `elvish`, `fish`, `powershell`, `zsh`, `nushell`"
        ),
    }
}

fn generate_man(output_dir: &str) {
    clap_mangen::generate_to(CommandArgs::command(), output_dir).unwrap();
}
