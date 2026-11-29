use branchpad_core::{default_app_data_dir, APP_IDENTIFIER};

#[test]
fn xdg_data_home_takes_precedence_when_absolute() {
    let temporary = tempfile::tempdir().expect("temporary XDG root");
    let original = std::env::var_os("XDG_DATA_HOME");
    std::env::set_var("XDG_DATA_HOME", temporary.path());
    let result = default_app_data_dir();
    match original {
        Some(value) => std::env::set_var("XDG_DATA_HOME", value),
        None => std::env::remove_var("XDG_DATA_HOME"),
    }

    assert_eq!(
        result.expect("resolve XDG app data"),
        temporary.path().join(APP_IDENTIFIER)
    );
}

#[test]
fn home_local_share_is_the_fallback_for_relative_xdg_paths() {
    let temporary = tempfile::tempdir().expect("temporary HOME");
    let original_xdg = std::env::var_os("XDG_DATA_HOME");
    let original_home = std::env::var_os("HOME");
    std::env::set_var("XDG_DATA_HOME", "relative/path");
    std::env::set_var("HOME", temporary.path());
    let result = default_app_data_dir();
    match original_xdg {
        Some(value) => std::env::set_var("XDG_DATA_HOME", value),
        None => std::env::remove_var("XDG_DATA_HOME"),
    }
    match original_home {
        Some(value) => std::env::set_var("HOME", value),
        None => std::env::remove_var("HOME"),
    }

    assert_eq!(
        result.expect("resolve HOME app data"),
        temporary.path().join(".local/share").join(APP_IDENTIFIER)
    );
}
