//! This software is licensed under the MIT License. See LICENSE.md for details.

mod app;
mod assets;
mod config;
pub mod platform;
mod state;
mod support;
mod ui;

use anyhow::Result;
use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use clap_complete::{Shell, generate};
use std::io;

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum UiMode {
    Gui,
    Tui,
    Cli,
}

#[derive(Debug, Parser)]
#[command(name = "casmux", version, about)]
struct Args {
    #[arg(long, value_enum, global = true)]
    ui: Option<UiMode>,
    #[arg(long, num_args = 1..=2, value_name = "ACTION [SHELL]")]
    shell: Vec<String>,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    List,
    New {
        name: String,
        #[arg(long)]
        cwd: Option<std::path::PathBuf>,
    },
    Rename {
        old_name: String,
        new_name: String,
    },
    Kill {
        name: String,
    },
    ConfigPath,
    DefaultConfig,
    About,
    Licenses,
}

fn main() -> Result<()> {
    let args = Args::parse();
    if !args.shell.is_empty() {
        let action = args.shell.first().map(String::as_str).unwrap_or_default();
        let shell_name = args
            .shell
            .get(1)
            .map(String::as_str)
            .map(str::to_owned)
            .or_else(|| {
                std::env::var("SHELL")
                    .ok()
                    .and_then(|value| value.rsplit('/').next().map(str::to_owned))
            })
            .unwrap_or_else(|| "bash".to_owned());
        let shell = match shell_name.as_str() {
            "bash" => Shell::Bash,
            "zsh" => Shell::Zsh,
            "fish" => Shell::Fish,
            "powershell" | "pwsh" => Shell::PowerShell,
            "sh" | "dash" | "ksh" if action == "init" => {
                println!("# casmux has no completion script for this shell");
                return Ok(());
            }
            "sh" | "dash" | "ksh" => anyhow::bail!("unsupported completion shell: {shell_name}"),
            _ => anyhow::bail!("unsupported shell: {shell_name}"),
        };
        match action {
            "completions" => {
                let mut command = Args::command();
                generate(shell, &mut command, "casmux", &mut io::stdout());
            }
            "init" => match shell {
                Shell::Bash => println!("source <(casmux --shell completions bash)"),
                Shell::Zsh => println!("source <(casmux --shell completions zsh)"),
                Shell::Fish => println!("casmux --shell completions fish | source"),
                Shell::PowerShell => println!(
                    "casmux --shell completions powershell | Out-String | Invoke-Expression"
                ),
                _ => {}
            },
            _ => anyhow::bail!("usage: casmux --shell completions|init [SHELL]"),
        }
        return Ok(());
    }

    let settings = config::Settings::load()?;
    if let Some(command) = args.command {
        return ui::cli::run_command(command);
    }
    let mode = args.ui.unwrap_or_else(|| app::detect_ui_mode(&settings));
    match mode {
        UiMode::Cli => ui::cli::run(),
        UiMode::Tui => ui::tui::run(),
        UiMode::Gui => ui::gui::run(),
    }
}

#[cfg(test)]
mod tests {
    use super::{Args, UiMode};
    use clap::Parser;

    #[test]
    fn explicit_ui_mode_is_parsed() {
        let args = Args::try_parse_from(["casmux", "--ui", "tui"]).expect("valid arguments");
        assert_eq!(args.ui, Some(UiMode::Tui));
    }

    #[test]
    fn completion_action_accepts_a_shell() {
        let args = Args::try_parse_from(["casmux", "--shell", "completions", "bash"])
            .expect("valid arguments");
        assert_eq!(args.shell, vec!["completions", "bash"]);
    }
}
