use crate::{
    Command, platform,
    state::{Pane, Session, Store, Window},
};
use anyhow::{Context, Result, ensure};
use std::env;

pub fn run() -> Result<()> {
    println!("casmux terminal multiplexer");
    println!("Run `casmux --help` for available options.");
    Ok(())
}

pub fn run_command(command: Command) -> Result<()> {
    match command {
        Command::List => {
            let state = store()?.load()?;
            if state.sessions.is_empty() {
                println!("No sessions");
            } else {
                for session in state.sessions {
                    println!("{}  {} windows", session.name, session.windows.len());
                }
            }
        }
        Command::New { name, cwd } => {
            validate_name(&name)?;
            let store = store()?;
            let mut state = store.load()?;
            ensure!(
                !state.sessions.iter().any(|session| session.name == name),
                "session {name:?} already exists"
            );
            let cwd = cwd.unwrap_or(env::current_dir().context("reading current directory")?);
            ensure!(
                cwd.is_dir(),
                "working directory {} does not exist",
                cwd.display()
            );
            let shell = env::var("SHELL").unwrap_or_else(|_| "sh".to_owned());
            state.sessions.push(Session {
                name: name.clone(),
                windows: vec![Window {
                    index: 1,
                    name: "main".to_owned(),
                    panes: vec![Pane {
                        index: 1,
                        cwd,
                        command: vec![shell],
                        agent: None,
                        agent_status: None,
                    }],
                }],
            });
            store.save(&state)?;
            println!("Created session {name}");
        }
        Command::Rename { old_name, new_name } => {
            validate_name(&new_name)?;
            let store = store()?;
            let mut state = store.load()?;
            ensure!(
                !state
                    .sessions
                    .iter()
                    .any(|session| session.name == new_name),
                "session {new_name:?} already exists"
            );
            let session = state
                .sessions
                .iter_mut()
                .find(|session| session.name == old_name)
                .with_context(|| format!("session {old_name:?} does not exist"))?;
            session.name = new_name.clone();
            store.save(&state)?;
            println!("Renamed session to {new_name}");
        }
        Command::Kill { name } => {
            let store = store()?;
            let mut state = store.load()?;
            let before = state.sessions.len();
            state.sessions.retain(|session| session.name != name);
            ensure!(
                state.sessions.len() != before,
                "session {name:?} does not exist"
            );
            store.save(&state)?;
            println!("Removed session {name}");
        }
        Command::ConfigPath => println!("{}", crate::config::config_path()?.display()),
        Command::DefaultConfig => print!("{}", crate::assets::DEFAULT_CONFIG),
        Command::About => {
            println!("casmux {}", crate::support::VERSION);
            println!("Commit: {}", crate::support::COMMIT_ID);
            println!("Build epoch: {}", crate::support::BUILD_EPOCH);
            if !crate::support::OFFICIAL_SITE.is_empty() {
                println!("Site: {}", crate::support::OFFICIAL_SITE);
            }
        }
        Command::Licenses => print!("{}", crate::assets::LICENSE),
    }
    Ok(())
}

fn store() -> Result<Store> {
    Ok(Store::new(platform::data_dir()?.join("sessions.json")))
}

fn validate_name(name: &str) -> Result<()> {
    ensure!(
        !name.is_empty() && name.len() <= 64,
        "session name must be 1 to 64 bytes"
    );
    ensure!(
        name.bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte)),
        "session name may contain only letters, digits, dot, underscore, and hyphen"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::validate_name;

    #[test]
    fn rejects_path_separators_in_session_names() {
        assert!(validate_name("../outside").is_err());
    }

    #[test]
    fn accepts_common_session_names() {
        assert!(validate_name("agent-work_1").is_ok());
    }
}
