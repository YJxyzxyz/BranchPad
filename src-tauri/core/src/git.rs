use crate::repository_id;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HeadState {
    Branch { name: String, reference: String },
    Unborn { name: String, reference: String },
    Detached { commit: String },
}

impl HeadState {
    pub fn branch_key(&self) -> String {
        match self {
            Self::Branch { reference, .. } | Self::Unborn { reference, .. } => {
                format!("branch:{reference}")
            }
            Self::Detached { commit } => format!("detached:{commit}"),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GitRepository {
    pub worktree_root: PathBuf,
    pub git_dir: PathBuf,
    pub head: HeadState,
}

impl GitRepository {
    pub fn repository_id(&self) -> String {
        repository_id(&self.worktree_root)
    }

    pub fn refresh(&self) -> Result<Self, GitError> {
        inspect_repository(&self.worktree_root)
    }
}

#[derive(Debug)]
pub enum GitError {
    Io(std::io::Error),
    NotRepository(String),
    InvalidOutput(String),
    Command(String),
}

impl Display for GitError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "could not run Git: {error}"),
            Self::NotRepository(message) => write!(formatter, "not a Git worktree: {message}"),
            Self::InvalidOutput(message) => write!(formatter, "unexpected Git output: {message}"),
            Self::Command(message) => write!(formatter, "Git query failed: {message}"),
        }
    }
}

impl Error for GitError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<std::io::Error> for GitError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

pub fn inspect_repository(path: &Path) -> Result<GitRepository, GitError> {
    let worktree_root = query_path(path, &["rev-parse", "--show-toplevel"], true)?;
    let git_dir = query_path(&worktree_root, &["rev-parse", "--absolute-git-dir"], true)?;
    let symbolic_ref = run_git(&worktree_root, &["symbolic-ref", "-q", "HEAD"])?;

    let head = if symbolic_ref.status.success() {
        let reference = output_text(&symbolic_ref)?;
        if !reference.starts_with("refs/heads/") {
            return Err(GitError::InvalidOutput(format!(
                "unsupported symbolic HEAD target {reference:?}"
            )));
        }
        let name = reference["refs/heads/".len()..].to_owned();
        let ref_status = run_git(
            &worktree_root,
            &["show-ref", "--verify", "--quiet", &reference],
        )?;
        match ref_status.status.code() {
            Some(0) => HeadState::Branch { name, reference },
            Some(1) => HeadState::Unborn { name, reference },
            _ => return Err(command_failure("show-ref", &ref_status)),
        }
    } else if symbolic_ref.status.code() == Some(1) {
        let commit_output = run_git(&worktree_root, &["rev-parse", "--verify", "HEAD^{commit}"])?;
        if !commit_output.status.success() {
            return Err(command_failure("rev-parse HEAD", &commit_output));
        }
        let commit = output_text(&commit_output)?;
        if !(matches!(commit.len(), 40 | 64) && commit.bytes().all(|byte| byte.is_ascii_hexdigit()))
        {
            return Err(GitError::InvalidOutput(format!(
                "invalid detached commit {commit:?}"
            )));
        }
        HeadState::Detached { commit }
    } else {
        return Err(command_failure("symbolic-ref HEAD", &symbolic_ref));
    };

    Ok(GitRepository {
        worktree_root,
        git_dir,
        head,
    })
}

fn query_path(path: &Path, arguments: &[&str], not_repository: bool) -> Result<PathBuf, GitError> {
    let output = run_git(path, arguments)?;
    if !output.status.success() {
        let message = output_error(&output);
        return Err(if not_repository {
            GitError::NotRepository(message)
        } else {
            GitError::Command(message)
        });
    }
    let path = output_text(&output)?;
    if path.is_empty() || path.contains('\0') {
        return Err(GitError::InvalidOutput(
            "repository path is empty or contains NUL".to_owned(),
        ));
    }
    Ok(PathBuf::from(path))
}

fn run_git(path: &Path, arguments: &[&str]) -> Result<Output, GitError> {
    Command::new("git")
        .arg("--no-optional-locks")
        .arg("-C")
        .arg(path)
        .args(arguments)
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .map_err(GitError::Io)
}

fn output_text(output: &Output) -> Result<String, GitError> {
    let text = String::from_utf8(output.stdout.clone())
        .map_err(|_| GitError::InvalidOutput("output is not valid UTF-8".to_owned()))?;
    Ok(text.trim_end_matches(['\r', '\n']).to_owned())
}

fn output_error(output: &Output) -> String {
    let message = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    if message.is_empty() {
        format!("exit status {}", output.status)
    } else {
        message
    }
}

fn command_failure(operation: &str, output: &Output) -> GitError {
    GitError::Command(format!("{operation}: {}", output_error(output)))
}
