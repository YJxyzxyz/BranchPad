use crate::{inspect_repository, GitError, GitRepository, HeadState};
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

pub const DEFAULT_POLL_INTERVAL: Duration = Duration::from_secs(1);

pub struct BranchWatcher {
    _watcher: RecommendedWatcher,
    receiver: Receiver<notify::Result<Event>>,
    head_path: PathBuf,
}

impl BranchWatcher {
    pub fn watch(repository: &GitRepository) -> Result<Self, WatchError> {
        let head_path = repository.git_dir.join("HEAD");
        let (sender, receiver) = channel();
        let mut watcher = notify::recommended_watcher(move |event| {
            let _ = sender.send(event);
        })?;
        watcher.watch(&repository.git_dir, RecursiveMode::NonRecursive)?;
        Ok(Self {
            _watcher: watcher,
            receiver,
            head_path,
        })
    }

    pub fn wait_for_change(&self, timeout: Duration) -> Result<bool, WatchError> {
        let deadline = Instant::now() + timeout;
        loop {
            let now = Instant::now();
            if now >= deadline {
                return Ok(false);
            }
            match self.receiver.recv_timeout(deadline - now) {
                Ok(Ok(event)) => {
                    if is_head_change(&event, &self.head_path) {
                        return Ok(true);
                    }
                }
                Ok(Err(error)) => return Err(WatchError::Notify(error)),
                Err(RecvTimeoutError::Timeout) => return Ok(false),
                Err(RecvTimeoutError::Disconnected) => return Err(WatchError::Disconnected),
            }
        }
    }
}

#[derive(Debug)]
pub enum WatchError {
    Notify(notify::Error),
    Disconnected,
    Git(GitError),
}

impl Display for WatchError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Notify(error) => write!(formatter, "file watcher failed: {error}"),
            Self::Disconnected => write!(formatter, "file watcher disconnected"),
            Self::Git(error) => Display::fmt(error, formatter),
        }
    }
}

impl Error for WatchError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Notify(error) => Some(error),
            Self::Git(error) => Some(error),
            Self::Disconnected => None,
        }
    }
}

impl From<notify::Error> for WatchError {
    fn from(error: notify::Error) -> Self {
        Self::Notify(error)
    }
}

impl From<GitError> for WatchError {
    fn from(error: GitError) -> Self {
        Self::Git(error)
    }
}

pub fn poll_for_change(
    repository: &GitRepository,
    interval: Duration,
    timeout: Duration,
) -> Result<Option<HeadState>, WatchError> {
    let deadline = Instant::now() + timeout;
    loop {
        let current = inspect_repository(&repository.worktree_root)?;
        if current.head != repository.head {
            return Ok(Some(current.head));
        }
        let now = Instant::now();
        if now >= deadline {
            return Ok(None);
        }
        std::thread::sleep(interval.min(deadline - now));
    }
}

fn is_head_change(event: &Event, head_path: &Path) -> bool {
    matches!(
        event.kind,
        EventKind::Any | EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
    ) && event.paths.iter().any(|path| path == head_path)
}
