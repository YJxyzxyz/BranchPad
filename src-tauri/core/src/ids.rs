use sha2::{Digest, Sha256};
use std::path::Path;

pub fn repository_id(canonical_worktree_root: &Path) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"branchpad\0repository\0v1\0");
    hasher.update(canonical_worktree_root.as_os_str().as_encoded_bytes());
    format!("{:x}", hasher.finalize())
}

pub fn branch_pad_id(repository_id: &str, branch_key: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"branchpad\0pad\0v1\0");
    hasher.update(repository_id.as_bytes());
    hasher.update([0]);
    hasher.update(branch_key.as_bytes());
    format!("{:x}", hasher.finalize())
}
