mod git;
mod ids;
mod storage;
mod watch;

pub use git::{inspect_repository, GitError, GitRepository, HeadState};
pub use ids::{branch_pad_id, repository_id};
pub use storage::{DataStore, Pad};
pub use watch::{poll_for_change, BranchWatcher, WatchError, DEFAULT_POLL_INTERVAL};

use std::path::PathBuf;

pub const APP_IDENTIFIER: &str = "com.branchpad.dev";
pub const DATA_FORMAT_VERSION: u32 = 1;

pub fn default_app_data_dir() -> std::io::Result<PathBuf> {
    if let Some(path) = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from) {
        if path.is_absolute() {
            return Ok(path.join(APP_IDENTIFIER));
        }
    }

    let home = std::env::var_os("HOME").ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "neither an absolute XDG_DATA_HOME nor HOME is set",
        )
    })?;
    Ok(PathBuf::from(home)
        .join(".local")
        .join("share")
        .join(APP_IDENTIFIER))
}
