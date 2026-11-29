mod common;

use branchpad_core::{inspect_repository, poll_for_change, BranchWatcher, HeadState};
use common::Fixture;
use std::time::Duration;

#[test]
fn head_watcher_observes_an_external_branch_switch() {
    let fixture = Fixture::committed();
    let repository = inspect_repository(&fixture.repo).expect("inspect initial branch");
    let watcher = BranchWatcher::watch(&repository).expect("watch HEAD");
    let before = fixture.status();

    fixture.git(&["switch", "-c", "feature/watched"]);

    assert!(
        watcher
            .wait_for_change(Duration::from_secs(2))
            .expect("wait for HEAD event"),
        "no HEAD notification arrived within two seconds"
    );
    let changed = repository.refresh().expect("refresh branch after event");
    assert_eq!(
        changed.head,
        HeadState::Branch {
            name: "feature/watched".to_owned(),
            reference: "refs/heads/feature/watched".to_owned(),
        }
    );
    fixture.git(&["switch", "main"]);
    assert!(
        watcher
            .wait_for_change(Duration::from_secs(2))
            .expect("wait for second HEAD event"),
        "the watcher did not survive HEAD replacement"
    );
    assert_eq!(
        repository.refresh().expect("refresh second branch").head,
        HeadState::Branch {
            name: "main".to_owned(),
            reference: "refs/heads/main".to_owned(),
        }
    );
    assert_eq!(fixture.status(), before);
}

#[test]
fn polling_is_an_independent_manual_refresh_fallback() {
    let fixture = Fixture::committed();
    let repository = inspect_repository(&fixture.repo).expect("inspect initial branch");

    fixture.git(&["switch", "-c", "feature/polled"]);
    let changed = poll_for_change(
        &repository,
        Duration::from_millis(20),
        Duration::from_secs(2),
    )
    .expect("poll repository")
    .expect("branch change must be observed");

    assert_eq!(
        changed,
        HeadState::Branch {
            name: "feature/polled".to_owned(),
            reference: "refs/heads/feature/polled".to_owned(),
        }
    );
    assert_eq!(repository.refresh().expect("manual refresh").head, changed);
}
