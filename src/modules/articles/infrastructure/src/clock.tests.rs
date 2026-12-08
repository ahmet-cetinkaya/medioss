use articles_application::ports::Clock;
use chrono::Utc;

use super::SystemClock;

#[tokio::test]
async fn now_lies_between_surrounding_system_readings() {
    let before = Utc::now();
    let reading = SystemClock.now().await;
    let after = Utc::now();

    assert!(before <= reading);
    assert!(reading <= after);
}
