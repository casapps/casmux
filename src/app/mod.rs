use crate::{UiMode, config::Settings};
use std::io::IsTerminal;

pub fn detect_ui_mode(settings: &Settings) -> UiMode {
    if let Some(mode) = settings.ui.mode {
        return mode;
    }
    if let Ok(value) = std::env::var("CASMUX_UI") {
        match value.as_str() {
            "gui" => return UiMode::Gui,
            "tui" => return UiMode::Tui,
            "cli" => return UiMode::Cli,
            _ => {}
        }
    }

    let remote = [
        "SSH_CONNECTION",
        "SSH_CLIENT",
        "SSH_TTY",
        "MOSH_IP",
        "MOSH_KEY",
    ]
    .iter()
    .any(|name| std::env::var_os(name).is_some());
    let display = std::env::var_os("WAYLAND_DISPLAY").is_some()
        || std::env::var_os("DISPLAY").is_some()
        || cfg!(target_os = "windows")
        || cfg!(target_os = "macos");
    let interactive = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();

    if display && interactive && !remote {
        UiMode::Gui
    } else if interactive
        && std::env::var("TERM").as_deref() != Ok("dumb")
        && std::env::var_os("CI").is_none()
        && std::env::var_os("NO_COLOR").is_none()
    {
        UiMode::Tui
    } else {
        UiMode::Cli
    }
}

#[cfg(test)]
mod tests {
    use super::detect_ui_mode;
    use crate::UiMode;
    use crate::config::{Settings, UiSettings};

    #[test]
    fn configured_mode_takes_priority() {
        let settings = Settings {
            ui: UiSettings {
                mode: Some(UiMode::Cli),
            },
        };
        assert_eq!(detect_ui_mode(&settings), UiMode::Cli);
    }
}
