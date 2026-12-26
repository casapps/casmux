use anyhow::{Result, anyhow};
use eframe::egui;

pub fn run() -> Result<()> {
    let state =
        crate::state::Store::new(crate::platform::data_dir()?.join("sessions.json")).load()?;
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "casmux",
        options,
        Box::new(|_| {
            Ok(Box::new(Welcome {
                sessions: state
                    .sessions
                    .iter()
                    .map(|session| session.name.clone())
                    .collect(),
            }))
        }),
    )
    .map_err(|error| anyhow!(error.to_string()))?;
    Ok(())
}

struct Welcome {
    sessions: Vec<String>,
}

impl eframe::App for Welcome {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(context, |ui| {
            ui.heading("casmux");
            if self.sessions.is_empty() {
                ui.label("No sessions yet. Create one with `casmux new NAME`.");
            } else {
                for session in &self.sessions {
                    ui.label(session);
                }
            }
        });
    }
}
