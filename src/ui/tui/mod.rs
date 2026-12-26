use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    widgets::{Block, Borders, Paragraph},
};
use std::{io, time::Duration};

pub fn run() -> Result<()> {
    let state_path = crate::platform::data_dir()?.join("sessions.json");
    let state = crate::state::Store::new(state_path).load()?;
    let sessions = state
        .sessions
        .iter()
        .map(|session| format!("{}  {} windows", session.name, session.windows.len()))
        .collect::<Vec<_>>();
    let mut terminal = ratatui::init();
    let result = run_loop(&mut terminal, &sessions);
    ratatui::restore();
    result
}

fn run_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    sessions: &[String],
) -> Result<()> {
    loop {
        terminal.draw(|frame| {
            let content = if sessions.is_empty() {
                "No sessions yet. Create one with `casmux new NAME`.".to_owned()
            } else {
                sessions.join("\n")
            };
            frame.render_widget(
                Paragraph::new(format!("{content}\n\nPress q to quit."))
                    .block(Block::default().title("casmux").borders(Borders::ALL)),
                frame.area(),
            );
        })?;
        if event::poll(Duration::from_millis(200))? {
            match event::read()? {
                Event::Key(key)
                    if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') =>
                {
                    break;
                }
                _ => {}
            }
        }
    }
    Ok(())
}
