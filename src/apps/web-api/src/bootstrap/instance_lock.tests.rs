use super::*;

#[test]
fn acquiring_lock_succeeds_and_prevents_concurrent_acquire() {
    let dir = tempfile::tempdir().unwrap();
    let lock1 = try_acquire(dir.path()).unwrap();
    let lock2 = try_acquire(dir.path());
    assert!(lock2.is_err());
    drop(lock1);
    let lock3 = try_acquire(dir.path());
    assert!(lock3.is_ok());
}
