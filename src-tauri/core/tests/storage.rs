mod common;

use branchpad_core::{branch_pad_id, inspect_repository, repository_id, DataStore, Pad};
use common::Fixture;
use std::fs;
use std::path::PathBuf;

fn app_data(fixture: &Fixture) -> PathBuf {
    fixture
        .repo
        .parent()
        .expect("fixture root")
        .join("system-app-data")
        .join("com.branchpad.dev")
}

#[test]
fn markdown_round_trips_after_a_store_restart_without_repository_changes() {
    let fixture = Fixture::committed();
    let repository = inspect_repository(&fixture.repo).expect("inspect fixture");
    let repository_id = repository.repository_id();
    let pad_id = branch_pad_id(&repository_id, &repository.head.branch_key());
    let store = DataStore::new(app_data(&fixture));
    let pad = Pad {
        branch_key: repository.head.branch_key(),
        markdown: "# 临时上下文\n\n- [ ] 验证重启恢复\n\n保留空行。\n".to_owned(),
    };
    let before = fixture.status();

    store
        .save_pad(&repository_id, &pad_id, &pad)
        .expect("save pad");
    let path = store.pad_path(&repository_id, &pad_id).expect("pad path");
    let persisted = fs::read_to_string(&path).expect("read Markdown pad");
    assert!(persisted.contains("branchpad-format-version: 1"));
    assert!(persisted.contains("# 临时上下文"));
    assert!(path.starts_with(store.root()));
    assert!(!path.starts_with(&fixture.repo));

    drop(store);
    let restarted = DataStore::new(app_data(&fixture));
    assert_eq!(
        restarted
            .load_pad(&repository_id, &pad_id)
            .expect("load pad"),
        Some(pad)
    );
    assert_eq!(fixture.status(), before);
}

#[test]
fn injected_write_failure_preserves_old_data_and_allows_retry() {
    let fixture = Fixture::committed();
    let repository = inspect_repository(&fixture.repo).expect("inspect fixture");
    let repository_id = repository.repository_id();
    let pad_id = branch_pad_id(&repository_id, &repository.head.branch_key());
    let store = DataStore::new(app_data(&fixture));
    let old_pad = Pad {
        branch_key: repository.head.branch_key(),
        markdown: "OLD-PAD\n".to_owned(),
    };
    store
        .save_pad(&repository_id, &pad_id, &old_pad)
        .expect("save old");
    let path = store.pad_path(&repository_id, &pad_id).expect("pad path");
    let old_bytes = fs::read(&path).expect("capture old bytes");

    let new_pad = Pad {
        markdown: "NEW-PAD\n".to_owned(),
        ..old_pad.clone()
    };
    let error = store
        .save_pad_with_injected_failure(&repository_id, &pad_id, &new_pad)
        .expect_err("injected failure must be reported");
    assert!(error.to_string().contains("injected failure"));
    assert_eq!(fs::read(&path).expect("old file survives"), old_bytes);
    assert_eq!(
        store.load_pad(&repository_id, &pad_id).expect("reload old"),
        Some(old_pad)
    );
    let entries = fs::read_dir(path.parent().expect("pad directory"))
        .expect("list pad directory")
        .map(|entry| entry.expect("directory entry").file_name())
        .collect::<Vec<_>>();
    assert_eq!(entries, vec![std::ffi::OsString::from("pad.md")]);

    store
        .save_pad(&repository_id, &pad_id, &new_pad)
        .expect("retry save");
    drop(store);
    let restarted = DataStore::new(app_data(&fixture));
    assert_eq!(
        restarted
            .load_pad(&repository_id, &pad_id)
            .expect("load retry"),
        Some(new_pad)
    );
    assert_eq!(fixture.status(), "");
}

#[test]
fn missing_pads_are_empty_and_unknown_versions_are_rejected() {
    let fixture = Fixture::committed();
    let repository = inspect_repository(&fixture.repo).expect("inspect fixture");
    let repository_id = repository.repository_id();
    let pad_id = branch_pad_id(&repository_id, &repository.head.branch_key());
    let store = DataStore::new(app_data(&fixture));
    assert_eq!(
        store.load_pad(&repository_id, &pad_id).expect("empty pad"),
        None
    );

    let path = store.pad_path(&repository_id, &pad_id).expect("pad path");
    fs::create_dir_all(path.parent().expect("pad directory")).expect("create pad directory");
    fs::write(
        &path,
        "---\nbranchpad-format-version: 999\nbranch-key: branch:refs/heads/main\n---\n",
    )
    .expect("write unknown version fixture");
    let error = store
        .load_pad(&repository_id, &pad_id)
        .expect_err("unknown version must be rejected");
    assert!(error.to_string().contains("unsupported format version 999"));
}

#[test]
fn ids_are_stable_isolated_and_cannot_escape_the_data_root() {
    let first = Fixture::committed();
    let second = Fixture::committed();
    let first_root = inspect_repository(&first.repo)
        .expect("first root")
        .worktree_root;
    let second_root = inspect_repository(&second.repo)
        .expect("second root")
        .worktree_root;
    let first_id = repository_id(&first_root);
    let second_id = repository_id(&second_root);
    assert_eq!(first_id, repository_id(&first_root));
    assert_ne!(first_id, second_id);
    assert_ne!(
        branch_pad_id(&first_id, "branch:refs/heads/main"),
        branch_pad_id(&second_id, "branch:refs/heads/main")
    );

    let store = DataStore::new(app_data(&first));
    assert!(store.pad_path("../escape", &first_id).is_err());
    assert!(store.pad_path(&first_id, "/absolute").is_err());
    let valid = store
        .pad_path(
            &first_id,
            &branch_pad_id(&first_id, "branch:refs/heads/main"),
        )
        .expect("valid IDs");
    assert!(valid.starts_with(app_data(&first)));
}
