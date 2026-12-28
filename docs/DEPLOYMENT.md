# Deployment Guide: MediOSS

This guide covers deploying MediOSS with its Rust backend and Astro frontend.

## Prerequisites

- Docker with the Compose plugin (`docker compose`) installed
- **ffmpeg** on the host PATH (meditation uploads are converted to Ogg Opus through it; without it the server starts but uploads answer 503)
- 128MB RAM minimum (256MB recommended for multiple users)
- 5GB storage space (10GB for multiple users)
- Basic terminal familiarity

## Deployment Options

### Option 1: Quick Start (Local Development)

Best for testing and personal use on a single machine.

```bash
# Clone the repository
git clone https://github.com/ahmet-cetinkaya/medioss.git
cd medioss

cp .env.example .env
# Edit .env: set MEDIOSS_ORIGIN, then set SESSION_SECRET and
# MEDIOSS_ENCRYPTION_KEY, each to its own output of this command
# (see Configuration below):
openssl rand -base64 32

# Start the application (or: make docker-up)
docker compose up -d

# Access the app
open http://localhost:3000
```

`docker-compose.yml` pulls the prebuilt multi-arch image (`linux/amd64`, `linux/arm64`) from `ghcr.io/ahmet-cetinkaya/medioss`, `latest` by default. Pin a release with `MEDIOSS_VERSION=1.2.2` in `.env`. You can also pull it by hand:

```bash
docker pull ghcr.io/ahmet-cetinkaya/medioss:1.2.2   # a pinned release
docker pull ghcr.io/ahmet-cetinkaya/medioss:latest  # the newest stable release
```

To build from local source instead, use `docker-compose.dev.yml`. The Makefile wraps it: `make docker-build`, `make docker-up`, `make docker-down`, `make docker-restart` and `make docker-logs`.

### Option 2: Home Server Deployment

Best for families or small groups (2-5 users).

```bash
# Clone to your home server
git clone https://github.com/ahmet-cetinkaya/medioss.git
cd medioss

# Create .env as in Option 1

# Configure for home use (optional)
cp docker-compose.yml compose.home.yml
# Edit compose.home.yml to adjust resource limits

# Start with custom configuration
docker compose -f compose.home.yml up -d

# Setup reverse proxy (recommended)
# Add Nginx/Caddy configuration for HTTPS
```

### Option 3: Remote Server Deployment

Best for remote access and multiple users.

#### 3.1. DigitalOcean/VPS Deployment

```bash
# SSH into your server
ssh user@your-server-ip

# Install Docker (if not already installed)
curl -fsSL https://get.docker.com -o get-docker.sh
sudo sh get-docker.sh

# Clone and deploy
git clone https://github.com/ahmet-cetinkaya/medioss.git
cd medioss
cp .env.example .env
# Edit .env as in Option 1
docker compose up -d

# Configure firewall
sudo ufw allow 80/tcp
sudo ufw allow 443/tcp
```

#### 3.2. Setup Domain Name and HTTPS

```bash
# Install Caddy (automatic HTTPS)
sudo apt install caddy

# Configure Caddy
echo "yourdomain.com {
    reverse_proxy localhost:3000
}" | sudo tee /etc/caddy/Caddyfile

# Restart Caddy
sudo systemctl restart caddy
```

### Option 4: Single Binary Deployment

For maximum performance and minimal resource usage.

```bash
# Build the Rust binary
cargo build --release

# Run directly (MEDIOSS_DATA_DIR, SESSION_SECRET, MEDIOSS_ENCRYPTION_KEY or
# MEDIOSS_ENCRYPTION_KEY_FILE, and MEDIOSS_ORIGIN are required;
# build the UI first with `make build-ui` or set MEDIOSS_STATIC_DIR)
./target/release/medioss

# Or install system-wide
sudo cp target/release/medioss /usr/local/bin/
medioss
```

## Configuration

### Environment Variables

Create a `.env` file in the project root:

```env
# Application
RUST_LOG=info
PORT=3000
# MEDIOSS_BIND=0.0.0.0   # listen address; 127.0.0.1 keeps the server local

# Runtime data (see ARCHITECTURE.md: Runtime Data and Media Security).
# Everything mutable — the SQLite file and uploaded media — lives under
# this one directory: $MEDIOSS_DATA_DIR/medioss.db and $MEDIOSS_DATA_DIR/media/
MEDIOSS_DATA_DIR=/data

# Session and request security
SESSION_SECRET=<strong-random-secret>
# 32 bytes, base64 or hex (openssl rand -base64 32). Keep a copy outside backups.
MEDIOSS_ENCRYPTION_KEY=<output-of-openssl>
MEDIOSS_ORIGIN=https://medioss.example
SESSION_TIMEOUT=7d
SESSION_COOKIE_SECURE=true

# Upload limits in bytes (optional; defaults shown)
# MEDIOSS_MAX_UPLOAD_BYTES=104857600        # meditation audio
# MEDIOSS_MAX_SOUND_UPLOAD_BYTES=104857600  # soundscape audio
# MEDIOSS_MAX_COVER_BYTES=5242880           # program cover

# Content-Security-Policy on pages: enforced (default), report-only or off
# MEDIOSS_CSP=enforced

# Optional paths
# MEDIOSS_STATIC_DIR=/srv/medioss/static               # built UI; the Docker image sets this
# MEDIOSS_BUILTIN_SOUNDS_DIR=/srv/medioss/builtin-sounds  # built-in sound set (see below)
```

The application reads these variables: `MEDIOSS_BIND`, `MEDIOSS_BUILTIN_SOUNDS_DIR`, `MEDIOSS_COMPRESSION`, `MEDIOSS_CSP`, `MEDIOSS_DATA_DIR`, `MEDIOSS_DEV_ORIGIN` (set by `make dev`; not for production), `MEDIOSS_ENCRYPTION_KEY`, `MEDIOSS_ENCRYPTION_KEY_FILE`, `MEDIOSS_MAX_COVER_BYTES`, `MEDIOSS_MAX_SOUND_UPLOAD_BYTES`, `MEDIOSS_MAX_UPLOAD_BYTES`, `MEDIOSS_ORIGIN`, `MEDIOSS_PERF_TIMING`, `MEDIOSS_STATIC_DIR`, `PORT`, `RUST_LOG`, `SESSION_COOKIE_SECURE`, `SESSION_SECRET` and `SESSION_TIMEOUT`. Anything else is ignored. There is no backup setting. See _Backup Strategy_ for backups.

`MEDIOSS_BUILTIN_SOUNDS_DIR` points at the directory with the built-in sound set (`manifest.json` and `LICENSE`). When it is unset the server probes `/srv/medioss/builtin-sounds` (where the Docker image ships the set) and then `./builtin-sounds`. `make run` and `make dev` do not set it, so a source checkout has no built-in sounds until you set it (the `.env` copied from `.env.example` does, with a path relative to the repo root), for example `MEDIOSS_BUILTIN_SOUNDS_DIR=$PWD/assets/sounds/soundscape-builtin make run`.

`MEDIOSS_MAX_UPLOAD_BYTES` (meditation audio, default 100 MiB), `MEDIOSS_MAX_SOUND_UPLOAD_BYTES` (soundscape audio, default 100 MiB) and `MEDIOSS_MAX_COVER_BYTES` (program cover, default 5 MiB) set the upload size limits. Each is a whole number of bytes from 1 to 10 GiB (`10737418240`); the application refuses to start on `0`, a non-number or a larger value, and the error names the variable. The effective limits are logged at startup. A declared size over the limit is answered with 413 before the body is read. Audio uploads (meditations and soundscape sounds) are streamed to a scratch file under `$MEDIOSS_DATA_DIR/tmp` and validated from disk, so memory use does not grow with the file; disk does: keep free space of at least twice the largest upload on the data volume (the staged input plus the converted copy), and budget that twice the cap for every upload that may run in parallel. Before reading the body, an upload is refused with 507 when the free space on the data volume is below the configured limit. Program covers and sound icons are small by design and still pass through memory. A reverse proxy has its own body limit: raise it to at least the largest upload limit plus 1 MiB for the multipart envelope (nginx: `client_max_body_size`, default 1 MB), or the proxy answers 413 before the request reaches MediOSS.

`MEDIOSS_CSP` sets the Content-Security-Policy on page responses: `enforced` (the default), `report-only` or `off`; any other value stops the application at start. The policy lets a page run only scripts from its own origin and the inline scripts the UI build ships (read from the built pages at start, so a rebuild needs no edit), and never `eval` or inline event handlers. Styles, fonts, audio, video and connections stay on the page's own origin, and the page cannot be shown inside another site's frame. Two limits are deliberate. Styles may be inline, because components set style attributes at run time; injected styles cannot run script, but they can change the look and, with remote images allowed, send page data to an `https:` host. Images may load from any `https:` address, so articles that link a remote image keep working; the image's host then learns the reader's IP address and reading time. Remote audio and video are not allowed: upload them. If the policy blocks something in your setup, set `report-only`, read the violations in the browser console, and change the setting back once fixed. A reverse proxy on another host or port needs no change, because the policy is relative to the page.

`MEDIOSS_COMPRESSION` is `on` (the default) or `off`; any other value stops the application at start. With `on`, pages, scripts, styles and JSON responses are sent gzip- or brotli-compressed when the browser accepts it. Audio, video, fonts, images, ranged reads (seeking in a long file) and responses that already carry a `Content-Encoding` are never compressed again. If a reverse proxy in front of MediOSS already compresses, set `off` so the work is done once.

A reverse proxy must pass the `List-Cursor` request header to MediOSS. Lists load in batches and the header asks for the next one; without it every batch is the first one, and the interface shows an error under the list.

`MEDIOSS_PERF_TIMING` is `0` (the default) or `1`; any other value stops the application at start. With `1`, every `/api` response carries a `Server-Timing: app;dur=<milliseconds>` header, so a performance run can read how long the server took. It is for measuring only (`make perf`, see `docs/PERFORMANCE.md`); leave it at `0` in production.

`MEDIOSS_DATA_DIR` has no default and the application refuses to start without it. There is no separate `DATABASE_URL` or `MEDIA_PATH`: both are derived from `MEDIOSS_DATA_DIR` so the runtime state stays a single directory to mount and back up. Temporary files for audio conversion also live there, in `$MEDIOSS_DATA_DIR/tmp`: the server empties and recreates that folder at startup and sets `TMPDIR` to it, so a read-only root filesystem (as in the Compose file) works. You can leave `tmp` out of backups. Run only one instance per `MEDIOSS_DATA_DIR`: a second instance would empty the first one's scratch folder in the middle of a conversion (SQLite also allows only one writer).

`SESSION_SECRET` is required and must be nonblank. Generate it with `openssl rand -base64 32`. It is actively used for constant-time first-run setup host-possession authorization. It is **not** a cookie-signing key: opaque session cookies contain random server-side session IDs.

`MEDIOSS_ENCRYPTION_KEY` or `MEDIOSS_ENCRYPTION_KEY_FILE` sets the server key that protects user data at rest (starting from the sealing release). Provide either variable (providing both or neither is an error). The value must be exactly 32 bytes after base64 or hex decoding. Keep the server key strictly outside the data directory and outside the backup set, and back it up separately. Losing the encryption key makes all encrypted user data permanently unrecoverable, with no recovery path. Backups made before conversion stay in plain form and should be destroyed or secured. Backups made after conversion still open with the server key. When deployed in containers, prefer `MEDIOSS_ENCRYPTION_KEY_FILE` pointing to a secret file to keep the key out of `docker inspect`. Disk encryption on the host is recommended. Note that an administrator who resets a password or can write directly to the database can take over an account and read its content. Furthermore, freed host filesystem blocks left by plain files are not wiped by the system.

`MEDIOSS_ORIGIN` is required and must be one absolute `http://` or `https://` origin, such as `https://medioss.example` or `http://localhost:3000`. Wildcards, credentials, paths, queries, and fragments are rejected. Default ports and host casing are normalized for strict origin comparison.

`SESSION_TIMEOUT` defaults to `7d` and accepts a positive whole number followed by `d`, `h`, `m`, or `s`. `SESSION_COOKIE_SECURE` defaults to `true` and accepts only literal `true` or `false`; setting it to `false` is intended only for deliberate local HTTP/LAN deployments and emits a startup warning.

### Docker Configuration

The image is defined in [`Dockerfile`](../Dockerfile) at the repository root. Read that file for the exact instructions; this section explains the reasoning behind its shape, which the file itself cannot tell you.

It builds in three stages:

1. **Frontend build.** A Node image installs the `src/apps/web-ui` dependencies from the lockfile and runs the Astro production build. Package manifests are copied before the rest of the source so dependency installation stays cached across source-only edits.
2. **Rust build.** A Rust image compiles the workspace, with the Astro output from stage 1 copied into `src/apps/web-api/static` first, so the frontend is embedded in the same build that produces the binary. The build is `--workspace`, not just `-p web-api`: the workspace crates are compiled and checked together, so a break in a sibling crate fails the image build instead of surfacing later at runtime.
3. **Runtime.** A slim Debian image carries only the compiled binary, the static assets, and the CA certificates plus `curl` that the healthcheck needs. Neither toolchain survives into the shipped image.

Two constraints are worth calling out, because breaking them produces confusing failures:

- **The builder image is pinned to a `-bookworm` tag.** The binary is dynamically linked against glibc, so the builder's glibc must be no newer than the runtime's. Default Rust tags track a newer Debian than `bookworm-slim`, and mixing them yields a `GLIBC_x.yz not found` crash at container start, long after the build reported success. The pinned toolchain version also matches `rust-toolchain.toml`.
- **The static assets ship at `MEDIOSS_STATIC_DIR`.** The runtime image sets that variable to the path it copied the Astro output to, which is why one process serves both the API and the UI without a second web server or a separate frontend container.

### Docker Compose Setup

The stack is defined in [`docker-compose.yml`](../docker-compose.yml) at the repository root, and `docker-compose.dev.yml` builds the same stack from local source (`make docker-up` / `make docker-down` drive that one). It declares one service and one named volume.

The service builds the image from the `Dockerfile` above, publishes the app on port 3000, restarts unless you stop it explicitly, and polls `/api/health` so an unhealthy container is visible in `docker ps` rather than silently serving errors. Its environment sets `MEDIOSS_DATA_DIR` to the mount point and passes required `SESSION_SECRET` and `MEDIOSS_ORIGIN` values and the server's encryption key (`MEDIOSS_ENCRYPTION_KEY` or `MEDIOSS_ENCRYPTION_KEY_FILE`) through from your shell or the `.env` file described above; the secrets are never baked into the image or committed. Session timeout and secure-cookie settings retain their documented defaults unless explicitly overridden.

`/data` is the single read-write mount for everything mutable: the `medioss.db` SQLite file and the `media/` directory where users' own meditation and white noise audio is stored. There is no separate media volume, so backing up the app means backing up one volume. Because the container runs as an unprivileged user, that mount is also the only path the process needs to write; the rest of the filesystem can stay untouched.

## Resource Requirements

Runtime data lives under `$MEDIOSS_DATA_DIR`:

```text
$MEDIOSS_DATA_DIR/
├── medioss.db                  # SQLite: identity + meditation tables
└── media/
    ├── meditation/             # program folders: audio (Ogg Opus) + covers
    ├── soundscape/             # built-in sound audio and icons
    └── identity/               # per-user avatars
```

Backups capture everything when they capture this directory. Restoring a backup restores the whole instance.

### Performance Characteristics

**Rust Backend Advantages:**

- **Memory**: 64-128MB at idle and under normal use; audio uploads are streamed to disk, so a large upload adds only a few MB of buffers, not the file size (disk, not RAM, is the constraint: free space of at least twice the largest upload, per parallel upload)
- **CPU**: Minimal utilization, efficient async I/O
- **Startup**: <1 second cold start time
- **Concurrency**: Handle 1000+ concurrent connections

### Resource Scaling

| Deployment Type | RAM   | Storage | CPU      | Users |
| --------------- | ----- | ------- | -------- | ----- |
| Personal        | 64MB  | 5GB     | Minimal  | 1     |
| Family          | 128MB | 10GB    | Low      | 2-5   |
| Community       | 256MB | 20GB    | Moderate | 5-20  |

## Volume Management

Compose names the data volume `<project>_app_data`. The project name defaults to the directory name, so a clone in `medioss/` gives `medioss_app_data`. Check the real name before you copy it into a command:

```bash
docker volume ls | grep app_data
```

## Backup Strategy

All state is in `$MEDIOSS_DATA_DIR`: the SQLite file `medioss.db` and the `media/` directory. Back up both together; a database without its media (or the reverse) is not a consistent copy. The application has no built-in backup job, and no backup script ships with the repository. Use the manual flow below and schedule it with host cron if you want it automated.

The runtime image contains no `sqlite3` binary, so the Docker flow uses a short-lived helper container that mounts the same volume.

### Manual Backup (Docker)

The service name is `backend` and the volume is `medioss_app_data` (see _Volume Management_). Stop the service for a copy that is guaranteed consistent:

```bash
mkdir -p backups
docker compose stop backend
docker run --rm -v medioss_app_data:/data:ro -v "$PWD/backups":/backup \
  alpine tar czf "/backup/medioss-$(date +%Y%m%d).tar.gz" -C /data .
docker compose start backend
```

To keep the service running, copy the database with the SQLite online backup command and archive the media next to it:

```bash
mkdir -p backups
docker run --rm -v medioss_app_data:/data:ro -v "$PWD/backups":/backup alpine sh -c '
  apk add --no-cache sqlite >/dev/null &&
  sqlite3 /data/medioss.db ".backup /backup/medioss.db" &&
  tar czf /backup/media.tar.gz -C /data media'
```

### Manual Backup (without Docker)

Run these on the host that has `$MEDIOSS_DATA_DIR`:

```bash
mkdir -p /path/to/backups
sqlite3 "$MEDIOSS_DATA_DIR/medioss.db" ".backup /path/to/backups/medioss.db"
tar czf /path/to/backups/media.tar.gz -C "$MEDIOSS_DATA_DIR" media
```

### Restore

Stop the service, then put the files back into an empty data directory or volume:

```bash
docker compose down
docker run --rm -v medioss_app_data:/data -v "$PWD/backups":/backup alpine \
  sh -c 'rm -rf /data/* && tar xzf /backup/medioss-YYYYMMDD.tar.gz -C /data && chown -R 10001:10001 /data'
docker compose up -d
```

For the online-backup pair, copy `medioss.db` to `/data/medioss.db`, extract `media.tar.gz` into `/data`, and keep the `10001:10001` ownership.

### Scheduled Backups

Put the manual commands in a script of your own and call it from the host crontab, for example daily at 02:00 (`BACKUP_DIR` is whatever directory you choose, such as `/var/backups/medioss`):

```bash
0 2 * * * cd /path/to/medioss && /path/to/your-backup-script.sh
```

Delete old archives in that script (for example `find "$BACKUP_DIR" -name 'medioss-*.tar.gz' -mtime +30 -delete`) and copy the archives off the host.

## Monitoring

### Health Checks

```bash
# Check if service is running
curl http://localhost:3000/api/health

# Check logs
docker compose logs -f backend

# Monitor resource usage
docker stats "$(docker compose ps -q backend)"
```

### Rust-Specific Monitoring

```bash
# Check memory usage (very low for Rust)
docker stats --no-stream "$(docker compose ps -q backend)"

# View application logs
docker compose logs -f backend | grep "INFO"

# Monitor database performance
docker run --rm -v medioss_app_data:/data:ro alpine sh -c 'apk add --no-cache sqlite >/dev/null && sqlite3 /data/medioss.db "PRAGMA integrity_check;"'
```

## Troubleshooting

### Common Issues

**Application won't start:**

```bash
# Check logs
docker compose logs backend

# Verify database permissions
docker compose exec backend ls -la /data/

# Check environment variables
docker compose config
```

**Database errors:**

```bash
# Reinitialize database
docker compose down -v
docker compose up -d
```

**Audio playback issues:**

- Verify browser supports Web Audio API
- Check audio permissions in browser settings
- Test with different audio formats

### Performance Tuning

```bash
# Adjust Rust logging level
export RUST_LOG=warn  # Reduce logging overhead

# Monitor memory usage (should be very low)
docker stats "$(docker compose ps -q backend)"
```

## Security Considerations

### Basic Security

1. **Use HTTPS** - Setup with Caddy or Nginx
2. **Firewall** - Only open necessary ports
3. **Updates** - Keep Rust dependencies updated
4. **Backups** - Regular, encrypted backup strategy

### Rust Security Features

- **Memory Safety**: Compile-time guarantees
- **SQL Injection Prevention**: SeaORM parameterizes all generated queries
- **Type Safety**: Strong type system prevents vulnerabilities
- **No Runtime**: Fewer attack surfaces than interpreted languages

### Advanced Security

```bash
# Restrict network access
# Add to docker-compose.yml:
networks:
  default:
    internal: true
```

## Encrypting stored user data

From this release the server seals members' mood notes, practice notes, mix names and avatar pictures before it stores them (XChaCha20-Poly1305, one random key per member, wrapped by the server key). Scores, times and every other field stay readable, so statistics and filters work as before.

**Before the first start of this release**

1. Set `MEDIOSS_ENCRYPTION_KEY` or `MEDIOSS_ENCRYPTION_KEY_FILE` (see _Environment Variables_). `scripts/setup.sh` generates a key into `.env` when none exists. A key file must lie outside the data directory.
2. Store a copy of the key outside the backup set, for example in a password manager. **Losing the key makes every sealed value unreadable, with no recovery.**
3. Take a backup copy of the whole data directory. A backup made now holds plain text and stays readable by anyone who gets it: destroy it, or keep it as secure as the live data.

**What the first start does.** Before it answers a request, the server seals every plain note, mix name and avatar, one value at a time. Each value is read back and compared before the plain form is dropped, so a run that is stopped (power loss, `kill`) can start again and finish; nothing is lost. It then compacts the database file (`VACUUM`) and truncates the journal, so the database files keep no plain copy of a value. Expect a short wait on a large instance; the conversion of the 0013 reference data set takes well under a minute. A server that cannot finish refuses to serve.

**Operator commands** (run on the host, with `MEDIOSS_DATA_DIR` and the key setting; the server must be stopped, because both commands refuse while it holds the lock on `$MEDIOSS_DATA_DIR/.medioss.lock`):

```bash
medioss encrypt-data   # seal everything still plain; also converts a plain value that was written into the database later
medioss decrypt-data   # write every value back as plain and remove the markers; refuses, writing nothing, if any value does not open
```

Both print how many values and avatars changed and are safe to run again. A sealed value that does not open (a deleted member's leftover, or a damaged value) is never sealed a second time: `encrypt-data` leaves it as it is, logs its table and row id, and counts it in the summary (a plain value of a member whose key does not open stays plain, is logged with the member's id, reads as unreadable and never stops a start, and the start logs a warning with the count; a plain value of a deleted member is blanked instead, because the member asked for erasure and the value was never sealed, so a request that raced the deletion leaves no plain text behind); the app shows it as unreadable and `decrypt-data` refuses until it is dealt with. `encrypt-data` also clears the conversion markers before it writes, so if you stop it part way, plain values are accepted on read until the next start finishes the conversion. The first start after the upgrade converts the data before it serves a request, and about 1,500 values take about 10 seconds, so a very large instance can take longer. If you run Docker, raise `start_period` of the health check in `docker-compose.yml` (now 5s) to cover that first start, or run `medioss encrypt-data` once before you start the server. Run them on a copy of the data directory first if you want to see the result. After `decrypt-data` the next start of this version seals everything again, so use it to go back to an older release (stop the server, run it, start the older version), or to hand the data to a tool that needs plain text.

**Rolling back.** Either restore the backup you took before the upgrade, or stop the server, run `medioss decrypt-data`, and start the older version.

**What this protects, and what it does not**

- It protects against someone who gets a copy of the database or a backup without the server key. It does not protect against an administrator: an administrator who resets a member's password signs in as that member and reads the notes through the app, and anyone who can write to the database can take over an account the same way.
- A key kept next to the data (for example `.env` beside `./.data` in one backup) removes the protection of that backup. Keep the key somewhere else. With Docker, prefer `MEDIOSS_ENCRYPTION_KEY_FILE` over a plain variable, which shows in `docker inspect`.
- The wiping is file level. Old copies kept by snapshots, copy-on-write file systems, SSD remapping or earlier backups are not wiped, and the blocks that held plain avatar files before the conversion are only freed, not overwritten. Disk encryption on the host stays recommended.
- Backups made before the conversion hold plain text. Backups made after it, or before a member was deleted, still open with the server key; deleting a member destroys their key in the live database only.
- A note that cannot be opened (a wrong key, a damaged row, a value moved in the database) shows as "This note cannot be read" and is left out of a data export. Re-importing an older export over such a note adds the note again.
- A request that races the deletion of a member can leave one sealed row behind. Nobody can open it, because the member's key is gone and a new one is refused.

## Upgrading

Back up first (see _Backup Strategy_).

```bash
# Prebuilt image (default): set MEDIOSS_VERSION in .env if you pin a release, then
docker compose pull && docker compose up -d

# Building from source instead
git pull origin main
docker compose -f docker-compose.dev.yml up -d --build   # or: make docker-up

# Database migrations (automatic)
# The Rust app handles migrations on startup
```

The release that adds encryption of stored user data needs a server key before it starts; read _Encrypting stored user data_ first.

### Rollbacks

Database migrations are irreversible by design: the identity migration's `down` refuses to run because reverting would destroy every account and the setup-claim state. To roll back a deployment, restore the database volume from a backup taken **before** the upgrade (see _Backup Strategy_), then start the previous image version.

## Performance Optimization

### Rust-Specific Optimizations

```bash
# Build with optimizations
cargo build --release

# Enable CPU-specific optimizations
RUSTFLAGS="-C target-cpu=native" cargo build --release

# Reduce binary size
strip target/release/medioss

# Profile memory usage
valgrind --tool=massif ./target/release/medioss
```

## Support

For issues and questions:

- GitHub Issues: [github.com/ahmet-cetinkaya/medioss/issues]
- Documentation: [docs/](./)
- Rust Community: [rust-lang.org](https://www.rust-lang.org)
