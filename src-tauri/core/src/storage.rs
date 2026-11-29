use crate::DATA_FORMAT_VERSION;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP_FILE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pad {
    pub branch_key: String,
    pub markdown: String,
}

#[derive(Clone, Debug)]
pub struct DataStore {
    root: PathBuf,
}

impl DataStore {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn pad_path(&self, repository_id: &str, pad_id: &str) -> io::Result<PathBuf> {
        validate_id(repository_id)?;
        validate_id(pad_id)?;
        Ok(self
            .root
            .join("repositories")
            .join(repository_id)
            .join("pads")
            .join(pad_id)
            .join("pad.md"))
    }

    pub fn load_pad(&self, repository_id: &str, pad_id: &str) -> io::Result<Option<Pad>> {
        let path = self.pad_path(repository_id, pad_id)?;
        let contents = match fs::read_to_string(path) {
            Ok(contents) => contents,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        parse_pad(&contents).map(Some)
    }

    pub fn save_pad(&self, repository_id: &str, pad_id: &str, pad: &Pad) -> io::Result<()> {
        self.save_pad_inner(repository_id, pad_id, pad, false)
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub fn save_pad_with_injected_failure(
        &self,
        repository_id: &str,
        pad_id: &str,
        pad: &Pad,
    ) -> io::Result<()> {
        self.save_pad_inner(repository_id, pad_id, pad, true)
    }

    fn save_pad_inner(
        &self,
        repository_id: &str,
        pad_id: &str,
        pad: &Pad,
        fail_before_replace: bool,
    ) -> io::Result<()> {
        if pad.branch_key.is_empty() || pad.branch_key.contains(['\r', '\n']) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "branch key must be one non-empty line",
            ));
        }
        let path = self.pad_path(repository_id, pad_id)?;
        let parent = path
            .parent()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "pad path has no parent"))?;
        fs::create_dir_all(parent)?;
        let contents = serialize_pad(pad);
        atomic_replace(parent, &path, contents.as_bytes(), fail_before_replace)
    }
}

fn serialize_pad(pad: &Pad) -> String {
    format!(
        "---\nbranchpad-format-version: {DATA_FORMAT_VERSION}\nbranch-key: {}\n---\n{}",
        pad.branch_key, pad.markdown
    )
}

fn parse_pad(contents: &str) -> io::Result<Pad> {
    let remainder = contents
        .strip_prefix("---\nbranchpad-format-version: ")
        .ok_or_else(|| invalid_data("missing BranchPad front matter"))?;
    let (version, remainder) = remainder
        .split_once('\n')
        .ok_or_else(|| invalid_data("missing format version line"))?;
    let version = version
        .parse::<u32>()
        .map_err(|_| invalid_data("invalid format version"))?;
    if version != DATA_FORMAT_VERSION {
        return Err(invalid_data(format!(
            "unsupported format version {version}"
        )));
    }
    let remainder = remainder
        .strip_prefix("branch-key: ")
        .ok_or_else(|| invalid_data("missing branch key"))?;
    let (branch_key, markdown) = remainder
        .split_once("\n---\n")
        .ok_or_else(|| invalid_data("missing front matter terminator"))?;
    if branch_key.is_empty() {
        return Err(invalid_data("branch key is empty"));
    }
    Ok(Pad {
        branch_key: branch_key.to_owned(),
        markdown: markdown.to_owned(),
    })
}

fn atomic_replace(
    parent: &Path,
    destination: &Path,
    contents: &[u8],
    fail_before_replace: bool,
) -> io::Result<()> {
    let sequence = NEXT_TEMP_FILE.fetch_add(1, Ordering::Relaxed);
    let temporary = parent.join(format!(".pad.md.{}.{sequence}.tmp", std::process::id()));
    let result = (|| {
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temporary)?;
        file.write_all(contents)?;
        file.sync_all()?;
        if fail_before_replace {
            return Err(io::Error::other("injected failure before atomic replace"));
        }
        fs::rename(&temporary, destination)?;
        File::open(parent)?.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        match fs::remove_file(&temporary) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(_) => {}
        }
    }
    result
}

fn validate_id(id: &str) -> io::Result<()> {
    if id.len() == 64
        && id
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "ID must be 64 lowercase hexadecimal characters",
        ))
    }
}

fn invalid_data(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}
