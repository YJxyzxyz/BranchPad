mod common;

use branchpad_core::{inspect_repository, HeadState};
use common::Fixture;

#[test]
fn detects_a_normal_branch_without_touching_the_worktree() {
    let fixture = Fixture::committed();
    let before = fixture.status();

    let repository = inspect_repository(&fixture.repo).expect("inspect normal branch");

    assert_eq!(
        repository.head,
        HeadState::Branch {
            name: "main".to_owned(),
            reference: "refs/heads/main".to_owned(),
        }
    );
    assert_eq!(repository.worktree_root, fixture.repo);
    assert!(repository.git_dir.is_absolute());
    assert_eq!(repository.head.branch_key(), "branch:refs/heads/main");
    assert_eq!(fixture.status(), before);
}

#[test]
fn detects_an_unborn_branch_in_an_empty_repository() {
    let fixture = Fixture::new();
    let before = fixture.status();

    let repository = inspect_repository(&fixture.repo).expect("inspect empty repository");

    assert_eq!(
        repository.head,
        HeadState::Unborn {
            name: "main".to_owned(),
            reference: "refs/heads/main".to_owned(),
        }
    );
    assert_eq!(fixture.status(), before);
}

#[test]
fn detects_detached_head_by_commit() {
    let fixture = Fixture::committed();
    let commit = fixture.git(&["rev-parse", "HEAD"]);
    fixture.git(&["checkout", "--detach"]);
    let before = fixture.status();

    let repository = inspect_repository(&fixture.repo).expect("inspect detached HEAD");

    assert_eq!(
        repository.head,
        HeadState::Detached {
            commit: commit.clone()
        }
    );
    assert_eq!(repository.head.branch_key(), format!("detached:{commit}"));
    assert_eq!(fixture.status(), before);
}

#[test]
fn preserves_unicode_branch_names() {
    let fixture = Fixture::committed();
    fixture.git(&["switch", "-c", "功能/演示"]);
    let before = fixture.status();

    let repository = inspect_repository(&fixture.repo).expect("inspect Unicode branch");

    assert_eq!(
        repository.head,
        HeadState::Branch {
            name: "功能/演示".to_owned(),
            reference: "refs/heads/功能/演示".to_owned(),
        }
    );
    assert_eq!(fixture.status(), before);
}
