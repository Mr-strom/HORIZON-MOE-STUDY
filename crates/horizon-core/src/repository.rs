use crate::domain::*;
use std::{
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::PathBuf,
};
pub const MAX_STATE_BYTES: u64 = 16 * 1024 * 1024;

pub trait Repository: Send {
    fn state_path(&self) -> Option<PathBuf> {
        None
    }
    fn load(&self) -> Result<Snapshot>;
    fn save(&self, state: &Snapshot) -> Result<()>;
}
pub struct JsonRepository {
    pub directory: PathBuf,
}
fn storage(error: impl std::fmt::Display) -> HorizonError {
    HorizonError::new(ErrorCode::Storage, format!("Local storage: {error}"))
}
impl Repository for JsonRepository {
    fn state_path(&self) -> Option<PathBuf> {
        Some(self.directory.join("state.json"))
    }
    fn load(&self) -> Result<Snapshot> {
        let path = self.directory.join("state.json");
        let file = match fs::File::open(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if self.directory.join("state.pending").exists() {
                    return Err(storage("state.json is missing but state.pending exists. Pending recovery data preserved; review it before creating new history."));
                }
                return Ok(Snapshot::default());
            }
            Err(e) => return Err(storage(e)),
        };
        if file.metadata().map_err(storage)?.len() > MAX_STATE_BYTES {
            return Err(storage("State exceeds 16 MiB. Original file preserved."));
        }
        let mut bytes = Vec::new();
        file.take(MAX_STATE_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(storage)?;
        if bytes.len() as u64 > MAX_STATE_BYTES {
            return Err(storage("State exceeds 16 MiB."));
        }
        let mut state: Snapshot = serde_json::from_slice(&bytes).map_err(storage)?;
        state.validate().map_err(storage)?;
        for session in &mut state.sessions {
            for message in &mut session.messages {
                if message.status == "streaming" {
                    message.status = "interrupted".into();
                }
            }
        }
        Ok(state)
    }
    fn save(&self, state: &Snapshot) -> Result<()> {
        state.validate()?;
        let bytes = serde_json::to_vec(state).map_err(storage)?;
        if bytes.len() as u64 > MAX_STATE_BYTES {
            return Err(storage(
                "Storage limit reached (16 MiB). Delete an older conversation.",
            ));
        }
        fs::create_dir_all(&self.directory).map_err(storage)?;
        let tmp = self.directory.join("state.pending");
        // Preserve leftover recovery data; only retry an exact prepared copy.
        if tmp.exists() {
            let file = fs::File::open(&tmp).map_err(storage)?;
            let mut pending = Vec::new();
            file.take(MAX_STATE_BYTES + 1)
                .read_to_end(&mut pending)
                .map_err(storage)?;
            if pending != bytes {
                return Err(storage("A different or partial state.pending exists. Both files preserved; review recovery data before saving."));
            }
            return fs::rename(tmp, self.directory.join("state.json")).map_err(storage);
        }
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(storage)?;
        file.write_all(&bytes).map_err(storage)?;
        file.sync_all().map_err(storage)?;
        drop(file);
        // Same-directory replacement; a failed write never destroys the previous state.
        fs::rename(tmp, self.directory.join("state.json")).map_err(storage)?;
        Ok(())
    }
}
