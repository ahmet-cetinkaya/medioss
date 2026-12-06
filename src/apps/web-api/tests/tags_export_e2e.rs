//! Tags belong to the instance, not to the member: a data export never holds
//! one (spec 0014, FR-017). Drives the real `medioss` binary.

use std::{
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

use tokio::io::{AsyncReadExt, AsyncWriteExt};

const SETUP_SECRET: &str = "e2e-tags-export-secret";
const PASSWORD: &str = "correct-horse-battery";
const BOUNDARY: &str = "e2e-tags-export-boundary";
const TAG_NAME: &str = "ZephyrTagName";
const HEALTH_DEADLINE: Duration = Duration::from_secs(15);

struct E2eServer {
    child: Child,
    port: u16,
    _data_dir: tempfile::TempDir,
}

impl Drop for E2eServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

struct Reply {
    status: u16,
    head: String,
    body: String,
}

impl E2eServer {
    async fn spawn() -> Self {
        let data_dir = tempfile::tempdir().unwrap();
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let child = Command::new(env!("CARGO_BIN_EXE_medioss"))
            .env("MEDIOSS_DATA_DIR", data_dir.path())
            .env("SESSION_SECRET", SETUP_SECRET)
            .env(
                "MEDIOSS_ENCRYPTION_KEY",
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            )
            .env("MEDIOSS_ORIGIN", "http://localhost")
            .env("SESSION_COOKIE_SECURE", "false")
            .env("PORT", port.to_string())
            .env("MEDIOSS_STATIC_DIR", "/nonexistent")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn medioss");
        let server = Self {
            child,
            port,
            _data_dir: data_dir,
        };
        server.wait_healthy().await;
        server
    }

    async fn wait_healthy(&self) {
        let deadline = Instant::now() + HEALTH_DEADLINE;
        while Instant::now() < deadline {
            if self
                .request("GET", "/api/health", &[], Vec::new())
                .await
                .status
                == 200
            {
                return;
            }
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
        panic!("server did not become healthy");
    }

    async fn request(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: Vec<u8>,
    ) -> Reply {
        let Ok(mut stream) = tokio::net::TcpStream::connect(("127.0.0.1", self.port)).await else {
            return Reply {
                status: 0,
                head: String::new(),
                body: String::new(),
            };
        };
        let mut head = format!(
            "{method} {path} HTTP/1.1\r\nhost: localhost\r\nconnection: close\r\norigin: http://localhost\r\ncontent-length: {}\r\n",
            body.len()
        );
        for (name, value) in headers {
            head.push_str(&format!("{name}: {value}\r\n"));
        }
        head.push_str("\r\n");
        stream.write_all(head.as_bytes()).await.unwrap();
        stream.write_all(&body).await.unwrap();
        let mut raw = Vec::new();
        stream.read_to_end(&mut raw).await.unwrap();
        let text = String::from_utf8_lossy(&raw).into_owned();
        let status = text
            .split_whitespace()
            .nth(1)
            .and_then(|code| code.parse().ok())
            .unwrap_or(0);
        let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
        Reply {
            status,
            head: head.to_owned(),
            body: body.to_owned(),
        }
    }

    async fn admin_cookie(&self) -> String {
        let setup = self
            .request(
                "POST",
                "/api/identity/setup",
                &[
                    ("x-setup-secret", SETUP_SECRET),
                    ("content-type", "application/json"),
                ],
                format!(r#"{{"email":"admin@example.com","password":"{PASSWORD}"}}"#).into_bytes(),
            )
            .await;
        assert_eq!(setup.status, 201, "admin setup");
        let login = self
            .request(
                "POST",
                "/api/identity/login",
                &[("content-type", "application/json")],
                format!(r#"{{"email":"admin@example.com","password":"{PASSWORD}"}}"#).into_bytes(),
            )
            .await;
        login
            .head
            .lines()
            .find_map(|line| {
                let (name, value) = line.split_once(':')?;
                name.eq_ignore_ascii_case("set-cookie")
                    .then(|| value.trim().split(';').next().unwrap().to_owned())
            })
            .expect("session cookie on login")
    }

    async fn send_json(&self, cookie: &str, method: &str, path: &str, json: &str) -> Reply {
        self.request(
            method,
            path,
            &[("cookie", cookie), ("content-type", "application/json")],
            json.as_bytes().to_vec(),
        )
        .await
    }

    async fn upload_meditation(&self, cookie: &str) -> i64 {
        let (content_type, body) = multipart(&[("title", "", b"Tagged Program".to_vec())]);
        let program = self
            .request(
                "POST",
                "/api/meditation/programs",
                &[("cookie", cookie), ("content-type", &content_type)],
                body,
            )
            .await;
        assert_eq!(program.status, 201, "program: {}", program.body);
        let program_id = first_id(&program.body);
        let (content_type, body) = multipart(&[
            ("name", "", b"Tagged".to_vec()),
            ("program_id", "", program_id.to_string().into_bytes()),
            ("file", "tagged.mp3", short_mp3()),
        ]);
        let upload = self
            .request(
                "POST",
                "/api/meditation/audio",
                &[("cookie", cookie), ("content-type", &content_type)],
                body,
            )
            .await;
        assert_eq!(upload.status, 201, "upload: {}", upload.body);
        first_id(&upload.body)
    }
}

fn first_id(json: &str) -> i64 {
    let start = json.find("\"id\":").unwrap() + 5;
    let end = json[start..].find(',').map_or(json.len(), |i| start + i);
    json[start..end].parse().unwrap()
}

fn multipart(fields: &[(&str, &str, Vec<u8>)]) -> (String, Vec<u8>) {
    let mut body = Vec::new();
    for (name, filename, bytes) in fields {
        body.extend_from_slice(format!("--{BOUNDARY}\r\n").as_bytes());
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
    body.extend_from_slice(format!("--{BOUNDARY}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={BOUNDARY}"), body)
}

/// One second of 440Hz MP3 made by ffmpeg.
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
    assert!(status.success(), "fixture generation failed");
    std::fs::read(&path).unwrap()
}

#[tokio::test]
async fn a_tagged_meditation_adds_no_tag_to_the_data_export() {
    let server = E2eServer::spawn().await;
    let cookie = server.admin_cookie().await;
    let meditation_id = server.upload_meditation(&cookie).await;

    let tag = server
        .send_json(
            &cookie,
            "POST",
            "/api/meditation/tags",
            &format!(r#"{{"name":"{TAG_NAME}"}}"#),
        )
        .await;
    assert_eq!(tag.status, 201, "tag: {}", tag.body);
    let assigned = server
        .send_json(
            &cookie,
            "PUT",
            &format!("/api/meditation/meditations/{meditation_id}/tags"),
            &format!(r#"{{"tag_ids":[{}]}}"#, first_id(&tag.body)),
        )
        .await;
    assert_eq!(assigned.status, 204, "assign: {}", assigned.body);

    let library = server
        .request(
            "GET",
            "/api/meditation/library",
            &[("cookie", &cookie)],
            Vec::new(),
        )
        .await;
    assert!(library.body.contains(TAG_NAME), "the library shows the tag");

    let export = server
        .request(
            "GET",
            "/api/portability/export/json",
            &[("cookie", &cookie)],
            Vec::new(),
        )
        .await;
    assert_eq!(export.status, 200, "export: {}", export.body);
    assert!(
        !export.body.to_lowercase().contains("tag"),
        "the export holds no tag: {}",
        export.body
    );
}
