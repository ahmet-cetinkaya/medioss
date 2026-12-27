//! End-to-end and integration tests for data protection sealing, key isolation,
//! unreadable markers, portability export/import, and secure deletion.

use std::{
    path::{Path, PathBuf},
    process::{Child, Command},
    time::{Duration, Instant},
};

use tokio::io::{AsyncReadExt, AsyncWriteExt};

const ENCRYPTION_KEY_1: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const ENCRYPTION_KEY_2: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";
const SETUP_SECRET: &str = "e2e-data-protection-secret";
const PASSWORD: &str = "correct-horse-battery";
const BOUNDARY: &str = "e2e-data-protection-boundary";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

struct ServerGuard {
    child: Child,
}

impl Drop for ServerGuard {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn origin() -> (String, String) {
    ("origin".to_owned(), "http://localhost".to_owned())
}

fn cookie_header(response: &Response) -> (String, String) {
    let value = response
        .header("set-cookie")
        .expect("session cookie on response")
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    ("cookie".to_owned(), value)
}

struct E2eServer {
    guard: ServerGuard,
    port: u16,
    stdout_path: PathBuf,
}

struct Response {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Response {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).to_string()
    }
}

impl E2eServer {
    async fn spawn(encryption_key: &str, data_dir_path: PathBuf) -> Self {
        let static_dir = tempfile::tempdir().unwrap();
        let port = free_port();
        let stdout_path = std::env::temp_dir().join(format!("medioss-test-{port}.log"));
        let stdout_file = std::fs::File::create(&stdout_path).unwrap();
        let stderr_file = stdout_file.try_clone().unwrap();

        let child = Command::new(env!("CARGO_BIN_EXE_medioss"))
            .env("MEDIOSS_DATA_DIR", &data_dir_path)
            .env("MEDIOSS_STATIC_DIR", static_dir.path())
            .env("SESSION_SECRET", SETUP_SECRET)
            .env("MEDIOSS_ENCRYPTION_KEY", encryption_key)
            .env("MEDIOSS_ORIGIN", "http://localhost")
            .env("SESSION_COOKIE_SECURE", "false")
            .env("PORT", port.to_string())
            .stdout(stdout_file)
            .stderr(stderr_file)
            .spawn()
            .expect("spawn medioss binary");

        let guard = ServerGuard { child };
        let server = Self {
            guard,
            port,
            stdout_path,
        };
        server.wait_healthy().await;
        server
    }

    async fn wait_healthy(&self) {
        let deadline = Instant::now() + Duration::from_secs(15);
        while Instant::now() < deadline {
            if let Some(response) = self.try_request("GET", "/api/health", &[], None).await {
                if response.status == 200 {
                    return;
                }
            }
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
        panic!("server did not become healthy in time");
    }

    async fn try_request(
        &self,
        method: &str,
        path: &str,
        headers: &[(String, String)],
        body: Option<Vec<u8>>,
    ) -> Option<Response> {
        let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", self.port))
            .await
            .ok()?;
        let mut raw =
            format!("{method} {path} HTTP/1.1\r\nhost: localhost\r\nconnection: close\r\n");
        for (name, value) in headers {
            raw.push_str(&format!("{name}: {value}\r\n"));
        }
        let body_bytes = body.unwrap_or_default();
        if !body_bytes.is_empty() || matches!(method, "POST" | "PUT" | "PATCH") {
            raw.push_str(&format!("content-length: {}\r\n", body_bytes.len()));
        }
        raw.push_str("\r\n");
        stream.write_all(raw.as_bytes()).await.ok()?;
        stream.write_all(&body_bytes).await.ok()?;

        let mut buffer = Vec::new();
        tokio::time::timeout(REQUEST_TIMEOUT, stream.read_to_end(&mut buffer))
            .await
            .expect("response arrives before the request timeout")
            .ok()?;
        Some(parse_response(&buffer))
    }

    async fn request(
        &self,
        method: &str,
        path: &str,
        headers: &[(String, String)],
        body: Option<Vec<u8>>,
    ) -> Response {
        self.try_request(method, path, headers, body)
            .await
            .expect("request completes successfully")
    }

    fn stop(mut self) {
        let _ = self.guard.child.kill();
        let _ = self.guard.child.wait();
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn parse_response(raw: &[u8]) -> Response {
    let split = raw
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .unwrap_or(raw.len());
    let head = String::from_utf8_lossy(&raw[..split]).to_string();
    let body = if split + 4 <= raw.len() {
        raw[split + 4..].to_vec()
    } else {
        Vec::new()
    };

    let mut lines = head.lines();
    let status_line = lines.next().unwrap_or_default();
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse().ok())
        .unwrap_or(0);
    let headers = lines
        .filter_map(|line| {
            line.split_once(':')
                .map(|(name, value)| (name.trim().to_owned(), value.trim().to_owned()))
        })
        .collect();

    Response {
        status,
        headers,
        body,
    }
}

async fn setup_admin(server: &E2eServer) -> String {
    let response = server
        .request(
            "POST",
            "/api/identity/setup",
            &[
                origin(),
                ("x-setup-secret".to_owned(), SETUP_SECRET.to_owned()),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(
                format!(r#"{{"email":"admin@example.com","password":"{PASSWORD}"}}"#).into_bytes(),
            ),
        )
        .await;
    assert_eq!(response.status, 201, "admin setup status");
    let login = server
        .request(
            "POST",
            "/api/identity/login",
            &[
                origin(),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(
                format!(r#"{{"email":"admin@example.com","password":"{PASSWORD}"}}"#).into_bytes(),
            ),
        )
        .await;
    assert_eq!(login.status, 200, "admin login status");
    cookie_header(&login).1
}

async fn create_member(server: &E2eServer, admin_cookie: &str, email: &str) -> String {
    let response = server
        .request(
            "POST",
            "/api/identity/users",
            &[
                origin(),
                ("cookie".to_owned(), admin_cookie.to_owned()),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(format!(r#"{{"email":"{email}","password":"{PASSWORD}"}}"#).into_bytes()),
        )
        .await;
    assert_eq!(
        response.status,
        201,
        "create member status: {}",
        response.text()
    );
    let login = server
        .request(
            "POST",
            "/api/identity/login",
            &[
                origin(),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(format!(r#"{{"email":"{email}","password":"{PASSWORD}"}}"#).into_bytes()),
        )
        .await;
    assert_eq!(login.status, 200, "member login status");
    cookie_header(&login).1
}

fn short_mp3() -> Vec<u8> {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("fixture.mp3");
    let status = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error"])
        .args(["-f", "lavfi", "-i", "sine=frequency=440:duration=1"])
        .args(["-c:a", "libmp3lame"])
        .arg(&path)
        .status()
        .expect("ffmpeg fixture");
    assert!(status.success(), "ffmpeg fixture generation failed");
    std::fs::read(&path).unwrap()
}

fn multipart(boundary: &str, fields: &[(&str, &str, Vec<u8>)]) -> (String, Vec<u8>) {
    let mut body = Vec::new();
    for (name, filename, bytes) in fields {
        body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        let disposition = if filename.is_empty() {
            format!("content-disposition: form-data; name=\"{name}\"\r\n\r\n")
        } else {
            format!(
                "content-disposition: form-data; name=\"{name}\"; filename=\"{filename}\"\r\ncontent-type: application/octet-stream\r\n\r\n"
            )
        };
        body.extend_from_slice(disposition.as_bytes());
        body.extend_from_slice(bytes);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

fn multipart_file_field(field_name: &str, file_name: &str, bytes: &[u8]) -> (String, Vec<u8>) {
    let mut body = Vec::new();
    body.extend_from_slice(format!("--{BOUNDARY}\r\n").as_bytes());
    body.extend_from_slice(
        format!(
            "content-disposition: form-data; name=\"{field_name}\"; filename=\"{file_name}\"\r\ncontent-type: application/json\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(bytes);
    body.extend_from_slice(b"\r\n");
    body.extend_from_slice(format!("--{BOUNDARY}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={BOUNDARY}"), body)
}

fn first_id(json: &str) -> i64 {
    let start = json.find("\"id\":").unwrap() + 5;
    let end = json[start..].find(',').map_or(json.len(), |i| start + i);
    json[start..end].parse().unwrap()
}

async fn upload_meditation(server: &E2eServer, admin_cookie: &str) -> i64 {
    let (content_type, body) = multipart(
        BOUNDARY,
        &[("title", "", b"Test Meditation Program".to_vec())],
    );
    let program = server
        .request(
            "POST",
            "/api/meditation/programs",
            &[
                origin(),
                ("cookie".to_owned(), admin_cookie.to_owned()),
                ("content-type".to_owned(), content_type),
            ],
            Some(body),
        )
        .await;
    assert_eq!(program.status, 201, "program creation: {}", program.text());
    let program_id = first_id(&program.text());

    let (content_type, body) = multipart(
        BOUNDARY,
        &[
            ("name", "", b"Test Audio".to_vec()),
            ("program_id", "", program_id.to_string().into_bytes()),
            ("file", "test.mp3", short_mp3()),
        ],
    );
    let upload = server
        .request(
            "POST",
            "/api/meditation/audio",
            &[
                origin(),
                ("cookie".to_owned(), admin_cookie.to_owned()),
                ("content-type".to_owned(), content_type),
            ],
            Some(body),
        )
        .await;
    assert_eq!(upload.status, 201, "audio upload: {}", upload.text());
    first_id(&upload.text())
}

async fn upload_sound(server: &E2eServer, admin_cookie: &str) -> i64 {
    let category_res = server
        .request(
            "POST",
            "/api/soundscape/categories",
            &[
                origin(),
                ("cookie".to_owned(), admin_cookie.to_owned()),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(
                serde_json::json!({"name": "Test Category"})
                    .to_string()
                    .into_bytes(),
            ),
        )
        .await;
    assert_eq!(
        category_res.status,
        201,
        "category creation: {}",
        category_res.text()
    );
    let category_id = first_id(&category_res.text());

    let (content_type, body) = multipart(
        BOUNDARY,
        &[
            ("name", "", b"Test Sound".to_vec()),
            ("category_id", "", category_id.to_string().into_bytes()),
            ("file", "sound.mp3", short_mp3()),
        ],
    );
    let sound_res = server
        .request(
            "POST",
            "/api/soundscape/sounds",
            &[
                origin(),
                ("cookie".to_owned(), admin_cookie.to_owned()),
                ("content-type".to_owned(), content_type),
            ],
            Some(body),
        )
        .await;
    assert_eq!(sound_res.status, 201, "sound upload: {}", sound_res.text());
    first_id(&sound_res.text())
}

async fn open_db(db_path: &Path) -> sqlx::SqlitePool {
    let db = web_api::bootstrap::database::open(db_path).await.unwrap();
    let conn = &db.connection;
    identity_infrastructure::migrate(conn).await.unwrap();
    meditation_infrastructure::migrations::migrate(conn)
        .await
        .unwrap();
    soundscape_infrastructure::migrations::migrate(conn)
        .await
        .unwrap();
    mood_tracker_infrastructure::migrations::migrate(conn)
        .await
        .unwrap();
    db.pool
}

fn walkdir_simple(dir: &Path) -> Vec<PathBuf> {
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

fn contains_utf8_or_utf16(bytes: &[u8], marker: &str) -> bool {
    let text = String::from_utf8_lossy(bytes);
    if text.contains(marker) {
        return true;
    }
    let utf16_le: Vec<u16> = marker.encode_utf16().collect();
    let mut le_bytes = Vec::new();
    for code in &utf16_le {
        le_bytes.extend_from_slice(&code.to_le_bytes());
    }
    if bytes
        .windows(le_bytes.len())
        .any(|window| window == le_bytes)
    {
        return true;
    }
    let mut be_bytes = Vec::new();
    for code in &utf16_le {
        be_bytes.extend_from_slice(&code.to_be_bytes());
    }
    bytes
        .windows(be_bytes.len())
        .any(|window| window == be_bytes)
}

#[tokio::test]
async fn sc001_byte_search_marker_absence() {
    let data_dir = tempfile::tempdir().unwrap();
    let server = E2eServer::spawn(ENCRYPTION_KEY_1, data_dir.path().to_path_buf()).await;
    let admin_cookie = setup_admin(&server).await;
    let member_cookie = create_member(&server, &admin_cookie, "member1@example.com").await;
    let meditation_id = upload_meditation(&server, &admin_cookie).await;
    let sound_id = upload_sound(&server, &admin_cookie).await;

    let marker = "ZXQV-secret-note-7731";

    let mood_res = server
        .request(
            "POST",
            "/api/mood",
            &[
                origin(),
                ("cookie".to_owned(), member_cookie.clone()),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(format!(r#"{{"score":4,"note":"{marker} mood"}}"#).into_bytes()),
        )
        .await;
    assert_eq!(mood_res.status, 200, "mood create: {}", mood_res.text());

    let note_res = server
        .request(
            "POST",
            &format!("/api/meditation/{meditation_id}/notes"),
            &[
                origin(),
                ("cookie".to_owned(), member_cookie.clone()),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(format!(r#"{{"text":"{marker} practice"}}"#).into_bytes()),
        )
        .await;
    assert_eq!(
        note_res.status,
        201,
        "practice note create: {}",
        note_res.text()
    );

    let mix_body = serde_json::json!({
        "name": format!("{marker} mix"),
        "items": [{"sound_id": sound_id, "volume": 50, "position": 0}]
    })
    .to_string();

    let mix_res = server
        .request(
            "POST",
            "/api/soundscape/mixes",
            &[
                origin(),
                ("cookie".to_owned(), member_cookie.clone()),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(mix_body.into_bytes()),
        )
        .await;
    assert_eq!(mix_res.status, 201, "mix create: {}", mix_res.text());

    let mood_list = server
        .request(
            "GET",
            "/api/mood",
            &[("cookie".to_owned(), member_cookie.clone())],
            None,
        )
        .await;
    assert!(mood_list.text().contains(marker));

    let notes_list = server
        .request(
            "GET",
            &format!("/api/meditation/{meditation_id}/notes"),
            &[("cookie".to_owned(), member_cookie.clone())],
            None,
        )
        .await;
    assert!(notes_list.text().contains(marker));

    let mixes_list = server
        .request(
            "GET",
            "/api/soundscape/mixes",
            &[("cookie".to_owned(), member_cookie.clone())],
            None,
        )
        .await;
    assert!(mixes_list.text().contains(marker));

    let files = walkdir_simple(data_dir.path());
    assert!(!files.is_empty());
    for path in files {
        let bytes = std::fs::read(&path).unwrap_or_default();
        assert!(
            !contains_utf8_or_utf16(&bytes, marker),
            "marker found in file while running: {path:?}"
        );
    }

    let stdout_path = server.stdout_path.clone();
    server.stop();

    let files = walkdir_simple(data_dir.path());
    for path in files {
        let bytes = std::fs::read(&path).unwrap_or_default();
        assert!(
            !contains_utf8_or_utf16(&bytes, marker),
            "marker found in file after stop: {path:?}"
        );
    }

    let log_bytes = std::fs::read(&stdout_path).unwrap_or_default();
    assert!(
        !contains_utf8_or_utf16(&log_bytes, marker),
        "marker found in server logs"
    );
}

#[tokio::test]
async fn sc002_exact_values_special_chars_and_long_note() {
    let data_dir = tempfile::tempdir().unwrap();
    let server = E2eServer::spawn(ENCRYPTION_KEY_1, data_dir.path().to_path_buf()).await;
    let admin_cookie = setup_admin(&server).await;
    let member_cookie = create_member(&server, &admin_cookie, "member2@example.com").await;
    let meditation_id = upload_meditation(&server, &admin_cookie).await;
    let sound_id = upload_sound(&server, &admin_cookie).await;

    let special_note = "🌟😊 ş ı ç ğ ü ö İ Ş Ç \nline2 with newline";
    let long_note = "a".repeat(10_000);
    let special_mix = "Mix 🌟 Türkçe şığüöİŞÇ \n newline";

    let r1 = server
        .request(
            "POST",
            "/api/mood",
            &[
                origin(),
                ("cookie".to_owned(), member_cookie.clone()),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(
                serde_json::json!({"score": 5, "note": special_note})
                    .to_string()
                    .into_bytes(),
            ),
        )
        .await;
    assert_eq!(r1.status, 200);

    let r2 = server
        .request(
            "POST",
            "/api/mood",
            &[
                origin(),
                ("cookie".to_owned(), member_cookie.clone()),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(
                serde_json::json!({"score": 3, "note": long_note})
                    .to_string()
                    .into_bytes(),
            ),
        )
        .await;
    assert_eq!(r2.status, 200);

    let r3 = server
        .request(
            "POST",
            &format!("/api/meditation/{meditation_id}/notes"),
            &[
                origin(),
                ("cookie".to_owned(), member_cookie.clone()),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(
                serde_json::json!({"text": special_note})
                    .to_string()
                    .into_bytes(),
            ),
        )
        .await;
    assert_eq!(r3.status, 201);

    let mix_body = serde_json::json!({
        "name": special_mix,
        "items": [{"sound_id": sound_id, "volume": 50, "position": 0}]
    })
    .to_string();

    let r4 = server
        .request(
            "POST",
            "/api/soundscape/mixes",
            &[
                origin(),
                ("cookie".to_owned(), member_cookie.clone()),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(mix_body.into_bytes()),
        )
        .await;
    assert_eq!(r4.status, 201, "mix create: {}", r4.text());

    let list_mood = server
        .request(
            "GET",
            "/api/mood",
            &[("cookie".to_owned(), member_cookie.clone())],
            None,
        )
        .await;
    let mood_json: serde_json::Value = serde_json::from_str(&list_mood.text()).unwrap();
    let notes_arr = mood_json["items"].as_array().expect("mood entries array");
    let found_special = notes_arr
        .iter()
        .any(|entry| entry["note"].as_str() == Some(special_note));
    let found_long = notes_arr
        .iter()
        .any(|entry| entry["note"].as_str() == Some(&long_note));
    assert!(found_special, "special note found exact equality");
    assert!(found_long, "long note found exact equality");

    let list_notes = server
        .request(
            "GET",
            &format!("/api/meditation/{meditation_id}/notes"),
            &[("cookie".to_owned(), member_cookie.clone())],
            None,
        )
        .await;
    let notes_json: serde_json::Value = serde_json::from_str(&list_notes.text()).unwrap();
    let practice_arr = notes_json["items"]
        .as_array()
        .expect("practice notes array");
    assert!(practice_arr
        .iter()
        .any(|entry| entry["text"].as_str() == Some(special_note)));

    let list_mixes = server
        .request(
            "GET",
            "/api/soundscape/mixes",
            &[("cookie".to_owned(), member_cookie.clone())],
            None,
        )
        .await;
    let mixes_json: serde_json::Value = serde_json::from_str(&list_mixes.text()).unwrap();
    let mixes_arr = mixes_json.as_array().expect("mixes array");
    assert!(mixes_arr
        .iter()
        .any(|entry| entry["name"].as_str() == Some(special_mix)));
}

#[tokio::test]
async fn sc003_moved_values_and_key_tampering() {
    let data_dir = tempfile::tempdir().unwrap();
    let server = E2eServer::spawn(ENCRYPTION_KEY_1, data_dir.path().to_path_buf()).await;
    let admin_cookie = setup_admin(&server).await;
    let member_a = create_member(&server, &admin_cookie, "member_a@example.com").await;

    // A creates two mood entries (so A has two entries with record IDs 1 and 2)
    let mood_a1 = server
        .request(
            "POST",
            "/api/mood",
            &[
                origin(),
                ("cookie".to_owned(), member_a.clone()),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(
                serde_json::json!({"score": 5, "note": "mood note one"})
                    .to_string()
                    .into_bytes(),
            ),
        )
        .await;
    assert_eq!(mood_a1.status, 200);

    let mood_a2 = server
        .request(
            "POST",
            "/api/mood",
            &[
                origin(),
                ("cookie".to_owned(), member_a.clone()),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(
                serde_json::json!({"score": 4, "note": "mood note two"})
                    .to_string()
                    .into_bytes(),
            ),
        )
        .await;
    assert_eq!(mood_a2.status, 200);

    // Also upload a meditation and create a practice note for A
    let med_id = upload_meditation(&server, &admin_cookie).await;
    let practice_note = server
        .request(
            "POST",
            &format!("/api/meditation/{med_id}/notes"),
            &[
                origin(),
                ("cookie".to_owned(), member_a.clone()),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(
                serde_json::json!({"text": "practice note one"})
                    .to_string()
                    .into_bytes(),
            ),
        )
        .await;
    assert_eq!(practice_note.status, 201);

    server.stop();

    let db_path = data_dir.path().join("medioss.db");
    let pool = open_db(&db_path).await;

    // Get note 1 ciphertext
    let cipher_1: String =
        sqlx::query_scalar("SELECT note FROM mood_tracker_entries ORDER BY id ASC LIMIT 1")
            .fetch_one(&pool)
            .await
            .unwrap();

    let user_a_id: i64 =
        sqlx::query_scalar("SELECT id FROM users WHERE email = 'member_a@example.com'")
            .fetch_one(&pool)
            .await
            .unwrap();

    // (i-a) Copy user A's mood note 1 ciphertext into another mood entry of A (entry 2)
    sqlx::query("UPDATE mood_tracker_entries SET note = ? WHERE id = (SELECT id FROM mood_tracker_entries ORDER BY id DESC LIMIT 1)")
        .bind(&cipher_1)
        .execute(&pool)
        .await
        .unwrap();

    // (i-b) Copy user A's mood note 1 ciphertext into the practice-note column of A
    sqlx::query("UPDATE meditation_notes SET text = ? WHERE user_id = ?")
        .bind(&cipher_1)
        .bind(user_a_id)
        .execute(&pool)
        .await
        .unwrap();

    pool.close().await;

    // Restart server and verify both read back as unreadable marker
    let server = E2eServer::spawn(ENCRYPTION_KEY_1, data_dir.path().to_path_buf()).await;
    let member_a_login = server
        .request(
            "POST",
            "/api/identity/login",
            &[
                origin(),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(
                format!(r#"{{"email":"member_a@example.com","password":"{PASSWORD}"}}"#)
                    .into_bytes(),
            ),
        )
        .await;
    let cookie_a = cookie_header(&member_a_login).1;

    let mood_list = server
        .request(
            "GET",
            "/api/mood",
            &[("cookie".to_owned(), cookie_a.clone())],
            None,
        )
        .await;
    assert_eq!(mood_list.status, 200);
    let mood_text = mood_list.text();
    assert!(
        mood_text.contains("\0unreadable:note") || mood_text.contains("\\u0000unreadable:note"),
        "moved mood note reads as unreadable marker: {}",
        mood_text
    );

    let notes_list = server
        .request(
            "GET",
            &format!("/api/meditation/{med_id}/notes"),
            &[("cookie".to_owned(), cookie_a.clone())],
            None,
        )
        .await;
    assert_eq!(notes_list.status, 200);
    let notes_text = notes_list.text();
    assert!(
        notes_text.contains("\0unreadable:note") || notes_text.contains("\\u0000unreadable:note"),
        "practice note with mood ciphertext reads as unreadable marker: {}",
        notes_text
    );

    // (ii) Key tampering: create member B via API, stop server, copy A's key row onto B
    let member_b_email = "member_b_tamper@example.com";
    let _member_b = create_member(&server, &admin_cookie, member_b_email).await;
    server.stop();

    let pool = open_db(&db_path).await;
    let user_b_id: i64 = sqlx::query_scalar("SELECT id FROM users WHERE email = ?")
        .bind(member_b_email)
        .fetch_one(&pool)
        .await
        .unwrap();

    let sealed_a: Vec<u8> =
        sqlx::query_scalar("SELECT sealed FROM data_protection_user_keys WHERE user_id = ?")
            .bind(user_a_id)
            .fetch_one(&pool)
            .await
            .unwrap();

    sqlx::query("INSERT OR REPLACE INTO data_protection_user_keys (user_id, sealed, created_at) VALUES (?, ?, datetime('now'))")
        .bind(user_b_id)
        .bind(&sealed_a)
        .execute(&pool)
        .await
        .unwrap();

    pool.close().await;

    let server = E2eServer::spawn(ENCRYPTION_KEY_1, data_dir.path().to_path_buf()).await;

    let member_b_login = server
        .request(
            "POST",
            "/api/identity/login",
            &[
                origin(),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(format!(r#"{{"email":"{member_b_email}","password":"{PASSWORD}"}}"#).into_bytes()),
        )
        .await;
    let cookie_b = cookie_header(&member_b_login).1;

    let new_mood_b = server
        .request(
            "POST",
            "/api/mood",
            &[
                origin(),
                ("cookie".to_owned(), cookie_b),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(
                serde_json::json!({"score": 5, "note": "new note by B"})
                    .to_string()
                    .into_bytes(),
            ),
        )
        .await;
    assert!(
        new_mood_b.status >= 400,
        "new write for B with tampered key is refused"
    );

    server.stop();
}

#[tokio::test]
async fn sc006_password_change_and_cli_reset() {
    let data_dir = tempfile::tempdir().unwrap();
    let server = E2eServer::spawn(ENCRYPTION_KEY_1, data_dir.path().to_path_buf()).await;
    let admin_cookie = setup_admin(&server).await;
    let member_cookie = create_member(&server, &admin_cookie, "member3@example.com").await;

    let mood_res = server
        .request(
            "POST",
            "/api/mood",
            &[
                origin(),
                ("cookie".to_owned(), member_cookie.clone()),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(
                serde_json::json!({"score": 4, "note": "persisted note"})
                    .to_string()
                    .into_bytes(),
            ),
        )
        .await;
    assert_eq!(mood_res.status, 200);

    let pw_change = server
        .request(
            "POST",
            "/api/identity/me/password",
            &[
                origin(),
                ("cookie".to_owned(), member_cookie),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(
                serde_json::json!({"email": "member3@example.com", "password": "new-password-123"})
                    .to_string()
                    .into_bytes(),
            ),
        )
        .await;
    assert_eq!(pw_change.status, 200);

    server.stop();

    let output = Command::new(env!("CARGO_BIN_EXE_medioss"))
        .arg("reset-password")
        .arg("member3@example.com")
        .env("MEDIOSS_DATA_DIR", data_dir.path())
        .env("MEDIOSS_ENCRYPTION_KEY", ENCRYPTION_KEY_1)
        .output()
        .expect("run reset-password cli");
    assert!(
        output.status.success(),
        "cli reset-password failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let server = E2eServer::spawn(ENCRYPTION_KEY_1, data_dir.path().to_path_buf()).await;
    let temp_pass = String::from_utf8_lossy(&output.stdout)
        .lines()
        .last()
        .unwrap_or("")
        .trim()
        .to_owned();
    let login = server
        .request(
            "POST",
            "/api/identity/login",
            &[
                origin(),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(
                serde_json::json!({"email": "member3@example.com", "password": temp_pass})
                    .to_string()
                    .into_bytes(),
            ),
        )
        .await;
    assert_eq!(login.status, 200);
    let cookie_3 = cookie_header(&login).1;

    let mood_list = server
        .request("GET", "/api/mood", &[("cookie".to_owned(), cookie_3)], None)
        .await;
    assert_eq!(mood_list.status, 200);
    assert!(mood_list.text().contains("persisted note"));

    server.stop();
}

#[tokio::test]
async fn sc008_export_import_different_keys() {
    let data_dir1 = tempfile::tempdir().unwrap();
    let server1 = E2eServer::spawn(ENCRYPTION_KEY_1, data_dir1.path().to_path_buf()).await;
    let admin1 = setup_admin(&server1).await;
    let member1 = create_member(&server1, &admin1, "export_user@example.com").await;

    let r = server1
        .request(
            "POST",
            "/api/mood",
            &[
                origin(),
                ("cookie".to_owned(), member1.clone()),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(
                serde_json::json!({"score": 5, "note": "exportable note"})
                    .to_string()
                    .into_bytes(),
            ),
        )
        .await;
    assert_eq!(r.status, 200);

    let export_res = server1
        .request(
            "GET",
            "/api/portability/export/json",
            &[origin(), ("cookie".to_owned(), member1)],
            None,
        )
        .await;
    assert_eq!(
        export_res.status, 200,
        "export status: {:?}",
        export_res.body
    );
    let export_bytes = export_res.body;

    server1.stop();

    let data_dir2 = tempfile::tempdir().unwrap();
    let server2 = E2eServer::spawn(ENCRYPTION_KEY_2, data_dir2.path().to_path_buf()).await;
    let admin2 = setup_admin(&server2).await;
    let member2 = create_member(&server2, &admin2, "import_user@example.com").await;

    let (content_type, body) = multipart_file_field("file", "medioss-export.json", &export_bytes);
    let import_res = server2
        .request(
            "POST",
            "/api/portability/import",
            &[
                origin(),
                ("cookie".to_owned(), member2.clone()),
                ("content-type".to_owned(), content_type),
            ],
            Some(body),
        )
        .await;
    assert_eq!(
        import_res.status, 200,
        "import status: {:?}",
        import_res.body
    );

    let mood2 = server2
        .request("GET", "/api/mood", &[("cookie".to_owned(), member2)], None)
        .await;
    assert_eq!(mood2.status, 200);
    assert!(mood2.text().contains("exportable note"));

    let files = walkdir_simple(data_dir2.path());
    for path in files {
        let bytes = std::fs::read(&path).unwrap_or_default();
        assert!(!contains_utf8_or_utf16(&bytes, "exportable note"));
    }

    server2.stop();
}

#[tokio::test]
async fn user_deletion_key_destruction_and_tombstone() {
    let data_dir = tempfile::tempdir().unwrap();
    let server = E2eServer::spawn(ENCRYPTION_KEY_1, data_dir.path().to_path_buf()).await;
    let admin_cookie = setup_admin(&server).await;
    let member_cookie = create_member(&server, &admin_cookie, "to_delete@example.com").await;

    let _ = server
        .request(
            "POST",
            "/api/mood",
            &[
                origin(),
                ("cookie".to_owned(), member_cookie.clone()),
                ("content-type".to_owned(), "application/json".to_owned()),
            ],
            Some(
                serde_json::json!({"score": 4, "note": "temp"})
                    .to_string()
                    .into_bytes(),
            ),
        )
        .await;

    server.stop();

    let db_path = data_dir.path().join("medioss.db");
    let pool = open_db(&db_path).await;

    let user_id: i64 =
        sqlx::query_scalar("SELECT id FROM users WHERE email = 'to_delete@example.com'")
            .fetch_one(&pool)
            .await
            .unwrap();

    pool.close().await;

    let server = E2eServer::spawn(ENCRYPTION_KEY_1, data_dir.path().to_path_buf()).await;

    let del_res = server
        .request(
            "DELETE",
            &format!("/api/identity/users/{user_id}"),
            &[origin(), ("cookie".to_owned(), admin_cookie)],
            None,
        )
        .await;
    assert_eq!(del_res.status, 204);

    server.stop();

    let pool = open_db(&db_path).await;

    let key_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM data_protection_user_keys WHERE user_id = ?")
            .bind(user_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(key_count, 0, "user key row destroyed");

    let tombstone_exists: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM data_protection_state WHERE key = ?")
            .bind(format!("deleted:{user_id}"))
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(tombstone_exists, 1, "tombstone set in state");

    pool.close().await;
}

#[tokio::test]
async fn secure_delete_pragma_on_pooled_connections() {
    let temp_dir = tempfile::tempdir().unwrap();
    let db_path = temp_dir.path().join("secure_delete.db");
    let database = web_api::bootstrap::database::open(&db_path).await.unwrap();

    let mut conn1 = database.pool.acquire().await.unwrap();
    let mut conn2 = database.pool.acquire().await.unwrap();

    let secure_delete_1: i64 = sqlx::query_scalar("PRAGMA secure_delete")
        .fetch_one(&mut *conn1)
        .await
        .unwrap();
    let secure_delete_2: i64 = sqlx::query_scalar("PRAGMA secure_delete")
        .fetch_one(&mut *conn2)
        .await
        .unwrap();

    assert_eq!(secure_delete_1, 1);
    assert_eq!(secure_delete_2, 1);

    // Pool::close waits for every checked-out connection, so return them first.
    drop(conn1);
    drop(conn2);
    database.pool.close().await;
}

const PLAIN_MARKER: &str = "ZXQV-plain-before-conversion-3308";

#[tokio::test]
async fn sc005_the_server_seals_plain_data_before_it_serves_and_wipes_the_copies() {
    let data_dir = tempfile::tempdir().unwrap();
    let server = E2eServer::spawn(ENCRYPTION_KEY_1, data_dir.path().to_path_buf()).await;
    let admin_cookie = setup_admin(&server).await;
    let member_cookie = create_member(&server, &admin_cookie, "plain@example.com").await;
    server.stop();

    // The state of an instance that never converted: a plain note, no marker.
    let db_path = data_dir.path().join("medioss.db");
    let pool = open_db(&db_path).await;
    let user_id: i64 = sqlx::query_scalar("SELECT id FROM users WHERE email = 'plain@example.com'")
        .fetch_one(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM data_protection_state WHERE key IN ('converted', 'wiped')")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO mood_tracker_entries (user_id, score, note, recorded_at, updated_at)
         VALUES (?, 3, ?, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
    )
    .bind(user_id)
    .bind(PLAIN_MARKER)
    .execute(&pool)
    .await
    .unwrap();
    pool.close().await;
    assert!(walkdir_simple(data_dir.path())
        .iter()
        .any(|path| contains_utf8_or_utf16(
            &std::fs::read(path).unwrap_or_default(),
            PLAIN_MARKER
        )));

    let server = E2eServer::spawn(ENCRYPTION_KEY_1, data_dir.path().to_path_buf()).await;
    let listed = server
        .request(
            "GET",
            "/api/mood",
            &[("cookie".to_owned(), member_cookie)],
            None,
        )
        .await;
    assert!(listed.text().contains(PLAIN_MARKER), "{}", listed.text());
    server.stop();

    for path in walkdir_simple(data_dir.path()) {
        let bytes = std::fs::read(&path).unwrap_or_default();
        assert!(
            !contains_utf8_or_utf16(&bytes, PLAIN_MARKER),
            "plain copy left in {path:?}"
        );
    }
}

#[tokio::test]
async fn the_conversion_commands_refuse_while_the_server_runs() {
    let data_dir = tempfile::tempdir().unwrap();
    let server = E2eServer::spawn(ENCRYPTION_KEY_1, data_dir.path().to_path_buf()).await;

    for command in ["encrypt-data", "decrypt-data"] {
        let output = Command::new(env!("CARGO_BIN_EXE_medioss"))
            .arg(command)
            .env("MEDIOSS_DATA_DIR", data_dir.path())
            .env("MEDIOSS_ENCRYPTION_KEY", ENCRYPTION_KEY_1)
            .output()
            .expect("run the conversion command");
        assert!(
            !output.status.success(),
            "{command} ran against a live server"
        );
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("already running"),
            "{command}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    server.stop();
}
