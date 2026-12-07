//! `prepare_server` mutates the process environment, so it runs in its own
//! test process.

use web_api::{bootstrap::prepare_server, config};

const KEY_VARIABLE: &str = "MEDIOSS_ENCRYPTION_KEY";
const TEST_KEY: &str = "0101010101010101010101010101010101010101010101010101010101010101";

#[test]
fn removes_the_key_from_the_environment_and_points_temp_files_at_the_data_dir() {
    let data = tempfile::tempdir().unwrap();
    let data_dir = data.path().display().to_string();
    std::env::set_var(KEY_VARIABLE, TEST_KEY);
    let loaded = config::from_vars(&|name| match name {
        "MEDIOSS_DATA_DIR" => Some(data_dir.clone()),
        "SESSION_SECRET" => Some("test-setup-secret".to_owned()),
        "MEDIOSS_ORIGIN" => Some("http://localhost".to_owned()),
        KEY_VARIABLE => Some(TEST_KEY.to_owned()),
        _ => None,
    })
    .unwrap();

    prepare_server(loaded).unwrap();

    assert!(std::env::var(KEY_VARIABLE).is_err());
    assert_eq!(
        std::env::var("TMPDIR").unwrap(),
        data.path().join("tmp").display().to_string()
    );
}
