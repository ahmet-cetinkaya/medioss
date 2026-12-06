//! Startup failures and validation e2e tests.

use sha2::{Digest, Sha256};
use std::{
    path::Path,
    process::Command,
    time::{Duration, Instant},
};

fn pick_free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn snapshot_dir(dir: &Path) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    let mut entries = Vec::new();
    if dir.exists() {
        let walker = walkdir_simple(dir);
        for path in walker {
            if path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|s| s.ends_with("-wal") || s.ends_with("-shm") || s == ".medioss.lock")
            {
                continue;
            }
            if path.is_file() {
                let bytes = std::fs::read(&path).unwrap_or_default();
                entries.push((path.strip_prefix(dir).unwrap().to_path_buf(), bytes));
            }
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    entries
}

fn walkdir_simple(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut result = Vec::new();
    if let Ok(read_dir) = std::fs::read_dir(dir) {
        for entry in read_dir.flatten() {
            let path = entry.path();
            if path.is_dir() {
                result.extend(walkdir_simple(&path));
            } else {
                result.push(path);
            }
        }
    }
    result
}

fn file_checksum(bytes: &[u8]) -> Vec<u8> {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher.finalize().to_vec()
}

#[test]
fn an_unusable_data_dir_is_reported_on_stderr() {
    let workdir = tempfile::tempdir().unwrap();
    let blocking_file = workdir.path().join("not-a-directory");
    std::fs::write(&blocking_file, b"").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_medioss"))
        .current_dir(workdir.path())
        .env_clear()
        .env("MEDIOSS_DATA_DIR", blocking_file.join("data"))
        .env("MEDIOSS_ORIGIN", "http://localhost:3000")
        .env("SESSION_SECRET", "startup-failure-test-secret")
        .output()
        .unwrap();

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("MEDIOSS_ENCRYPTION_KEY"), "{stderr}");
}

#[test]
fn missing_encryption_key_reports_error_naming_variable() {
    let workdir = tempfile::tempdir().unwrap();
    let data_dir = workdir.path().join("data");
    std::fs::create_dir_all(&data_dir).unwrap();

    let before_snapshot = snapshot_dir(&data_dir);

    let start = Instant::now();
    let output = Command::new(env!("CARGO_BIN_EXE_medioss"))
        .current_dir(workdir.path())
        .env_clear()
        .env("MEDIOSS_DATA_DIR", &data_dir)
        .env("MEDIOSS_ORIGIN", "http://localhost:3000")
        .env("SESSION_SECRET", "startup-failure-test-secret")
        .output()
        .unwrap();
    let duration = start.elapsed();

    assert!(duration < Duration::from_secs(3), "exited within 3s");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("MEDIOSS_ENCRYPTION_KEY"), "{stderr}");

    let after_snapshot = snapshot_dir(&data_dir);
    assert_eq!(before_snapshot.len(), after_snapshot.len());
    for ((p1, b1), (p2, b2)) in before_snapshot.iter().zip(after_snapshot.iter()) {
        assert_eq!(p1, p2);
        assert_eq!(file_checksum(b1), file_checksum(b2));
    }
}

#[test]
fn wrong_encryption_key_on_existing_db_fails() {
    let workdir = tempfile::tempdir().unwrap();
    let data_dir = workdir.path().join("data");
    let port = pick_free_port();
    let key_a = "QkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkI=";
    let key_b = "QUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUE=";

    // Run 1 with key A
    let mut child = Command::new(env!("CARGO_BIN_EXE_medioss"))
        .current_dir(workdir.path())
        .env_clear()
        .env("MEDIOSS_DATA_DIR", &data_dir)
        .env("MEDIOSS_ORIGIN", "http://localhost:3000")
        .env("SESSION_SECRET", "startup-failure-test-secret")
        .env("MEDIOSS_ENCRYPTION_KEY", key_a)
        .env("PORT", port.to_string())
        .env("SESSION_COOKIE_SECURE", "false")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();

    // Wait for health
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut healthy = false;
    while Instant::now() < deadline {
        if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() {
            healthy = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(healthy, "server must become healthy");

    // Graceful stop / kill
    child.kill().unwrap();
    let _ = child.wait();

    let before_snapshot = snapshot_dir(&data_dir);

    // Run 2 with key B
    let start = Instant::now();
    let output = Command::new(env!("CARGO_BIN_EXE_medioss"))
        .current_dir(workdir.path())
        .env_clear()
        .env("MEDIOSS_DATA_DIR", &data_dir)
        .env("MEDIOSS_ORIGIN", "http://localhost:3000")
        .env("SESSION_SECRET", "startup-failure-test-secret")
        .env("MEDIOSS_ENCRYPTION_KEY", key_b)
        .env("PORT", port.to_string())
        .env("SESSION_COOKIE_SECURE", "false")
        .output()
        .unwrap();
    let duration = start.elapsed();

    assert!(duration < Duration::from_secs(3), "exited within 3s");
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("MEDIOSS_ENCRYPTION_KEY"), "{stderr}");
    assert!(!stderr.contains(key_b), "key must not appear in stderr");
    assert!(!stdout.contains(key_b), "key must not appear in stdout");

    let after_snapshot = snapshot_dir(&data_dir);
    assert_eq!(before_snapshot.len(), after_snapshot.len());
    for ((p1, b1), (p2, b2)) in before_snapshot.iter().zip(after_snapshot.iter()) {
        assert_eq!(p1, p2);
        assert_eq!(file_checksum(b1), file_checksum(b2));
    }
}

#[test]
fn two_servers_on_one_data_dir_locks() {
    let workdir = tempfile::tempdir().unwrap();
    let data_dir = workdir.path().join("data");
    let port1 = pick_free_port();
    let port2 = pick_free_port();
    let key = "QkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkI=";

    let mut child1 = Command::new(env!("CARGO_BIN_EXE_medioss"))
        .current_dir(workdir.path())
        .env_clear()
        .env("MEDIOSS_DATA_DIR", &data_dir)
        .env("MEDIOSS_ORIGIN", "http://localhost:3000")
        .env("SESSION_SECRET", "startup-failure-test-secret")
        .env("MEDIOSS_ENCRYPTION_KEY", key)
        .env("PORT", port1.to_string())
        .env("SESSION_COOKIE_SECURE", "false")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();

    // Wait for first server to be healthy
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut healthy = false;
    while Instant::now() < deadline {
        if std::net::TcpStream::connect(("127.0.0.1", port1)).is_ok() {
            healthy = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(healthy, "server 1 must become healthy");

    // Try starting second server on same data dir
    let output = Command::new(env!("CARGO_BIN_EXE_medioss"))
        .current_dir(workdir.path())
        .env_clear()
        .env("MEDIOSS_DATA_DIR", &data_dir)
        .env("MEDIOSS_ORIGIN", "http://localhost:3000")
        .env("SESSION_SECRET", "startup-failure-test-secret")
        .env("MEDIOSS_ENCRYPTION_KEY", key)
        .env("PORT", port2.to_string())
        .env("SESSION_COOKIE_SECURE", "false")
        .output()
        .unwrap();

    child1.kill().unwrap();
    let _ = child1.wait();

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(
        stderr.contains("lock") || stderr.contains("instance"),
        "{stderr}"
    );
}

#[test]
fn key_file_inside_data_dir_is_refused() {
    let workdir = tempfile::tempdir().unwrap();
    let data_dir = workdir.path().join("data");
    std::fs::create_dir_all(&data_dir).unwrap();
    let key_file = data_dir.join("key.txt");
    std::fs::write(&key_file, "QkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkI=").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_medioss"))
        .current_dir(workdir.path())
        .env_clear()
        .env("MEDIOSS_DATA_DIR", &data_dir)
        .env("MEDIOSS_ORIGIN", "http://localhost:3000")
        .env("SESSION_SECRET", "startup-failure-test-secret")
        .env("MEDIOSS_ENCRYPTION_KEY_FILE", &key_file)
        .output()
        .unwrap();

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("MEDIOSS_ENCRYPTION_KEY_FILE"), "{stderr}");
}
