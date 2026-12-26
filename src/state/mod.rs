use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

const MAX_STATE_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SessionState {
    pub schema_version: u32,
    pub sessions: Vec<Session>,
}

impl Default for SessionState {
    fn default() -> Self {
        Self {
            schema_version: 1,
            sessions: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Session {
    pub name: String,
    pub windows: Vec<Window>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Window {
    pub index: u32,
    pub name: String,
    pub panes: Vec<Pane>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Pane {
    pub index: u32,
    pub cwd: PathBuf,
    pub command: Vec<String>,
    pub agent: Option<String>,
    pub agent_status: Option<String>,
}

pub struct Store {
    path: PathBuf,
}

impl Store {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn load(&self) -> Result<SessionState> {
        if !self.path.exists() {
            return Ok(SessionState::default());
        }
        let metadata = fs::metadata(&self.path)
            .with_context(|| format!("reading state metadata at {}", self.path.display()))?;
        ensure!(
            metadata.len() <= MAX_STATE_BYTES,
            "session state exceeds 8 MiB"
        );
        let source = fs::read(&self.path)
            .with_context(|| format!("reading session state at {}", self.path.display()))?;
        serde_json::from_slice(&source)
            .with_context(|| format!("parsing session state at {}", self.path.display()))
    }

    pub fn save(&self, state: &SessionState) -> Result<()> {
        let parent = self
            .path
            .parent()
            .context("state path has no parent directory")?;
        fs::create_dir_all(parent)
            .with_context(|| format!("creating state directory {}", parent.display()))?;
        set_private_dir(parent)?;
        let content = serde_json::to_vec_pretty(state).context("encoding session state")?;
        ensure!(
            content.len() as u64 <= MAX_STATE_BYTES,
            "session state exceeds 8 MiB"
        );
        let mut temp = tempfile::NamedTempFile::new_in(parent)
            .with_context(|| format!("creating a state file in {}", parent.display()))?;
        use std::io::Write;
        temp.write_all(&content).context("writing session state")?;
        temp.as_file().sync_all().context("syncing session state")?;
        set_private_file(temp.path())?;
        temp.persist(&self.path)
            .with_context(|| format!("replacing session state at {}", self.path.display()))?;
        Ok(())
    }
}

#[cfg(unix)]
fn set_private_dir(path: &std::path::Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
        .with_context(|| format!("protecting state directory {}", path.display()))
}

#[cfg(not(unix))]
fn set_private_dir(_path: &std::path::Path) -> Result<()> {
    Ok(())
}

#[cfg(unix)]
fn set_private_file(path: &std::path::Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))
        .with_context(|| format!("protecting state file {}", path.display()))
}

#[cfg(not(unix))]
fn set_private_file(_path: &std::path::Path) -> Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{SessionState, Store};
    use std::path::PathBuf;

    #[test]
    fn atomically_saves_and_loads_session_state() {
        let root = std::env::var_os("PROJECT_TMP_DIR")
            .map(PathBuf::from)
            .expect("PROJECT_TMP_DIR is set by the Docker test target");
        let run = tempfile::Builder::new()
            .prefix("casmux-")
            .tempdir_in(root.join("runs"))
            .expect("create project-scoped test directory");
        let store = Store::new(run.path().join("sessions.json"));
        let state = SessionState::default();
        store.save(&state).expect("save session state");
        assert_eq!(store.load().expect("load session state").schema_version, 1);
    }
}
