//! Test that scrub_key_settings removes MEDIOSS_ENCRYPTION_KEY and MEDIOSS_ENCRYPTION_KEY_FILE from environment.

use std::sync::Mutex;

static ENV_LOCK: Mutex<()> = Mutex::new(());

#[test]
fn scrub_key_settings_removes_variables() {
    let _guard = ENV_LOCK.lock().unwrap();
    std::env::set_var("MEDIOSS_ENCRYPTION_KEY", "some-key");
    std::env::set_var("MEDIOSS_ENCRYPTION_KEY_FILE", "/some/file");

    assert!(std::env::var("MEDIOSS_ENCRYPTION_KEY").is_ok());
    assert!(std::env::var("MEDIOSS_ENCRYPTION_KEY_FILE").is_ok());

    web_api::config::scrub_key_settings();

    assert!(std::env::var("MEDIOSS_ENCRYPTION_KEY").is_err());
    assert!(std::env::var("MEDIOSS_ENCRYPTION_KEY_FILE").is_err());
}
