# sanity-backup-s3

A small Rust CLI that backs up a Sanity dataset to S3-compatible object storage. It's meant to run on a schedule via cron or
Coolify.

## What it does

1. Downloads all documents of a Sanity dataset from the
   [export API](https://www.sanity.io/docs/export) (NDJSON, one document per line).
2. Saves them to a local file named `export-YYYY-MM-DD-HH-MM-SS.ndjson` (UTC).
3. Uploads that file to S3 as `<S3_PREFIX>/export-....ndjson`.
4. Deletes the local file after a successful upload.
5. Optionally sends a POST request to a healthcheck URL (healthchecks.io,
   Better Stack, ...), only if all steps above succeeded.

If Sanity answers with an error (e.g. a wrong token), the program stops with
exit code `1` and does not upload anything.

> Only documents are exported. Images and other assets are not included yet.

## The binary never deletes backups

This tool only **adds** files to the bucket. It never deletes anything from S3.
Old backups are removed by an **S3 lifecycle rule** on the bucket (see below).

Why:
- A bug in the backup job can't wipe existing backups.
- The job's S3 keys only need permission to upload, not to delete.
- Retention is a few lines of bucket config instead of code.

## Configuration

Every setting can be passed as a flag or as an environment variable. Locally,
the program also reads a `.env` file from the current folder.

Order of precedence: **flag → environment variable → `.env` file**.

| Flag | Env var | Required | Description |
|---|---|---|---|
| `--sanity-project-id` | `SANITY_PROJECT_ID` | yes | Sanity project ID |
| `--sanity-dataset` | `SANITY_DATASET` | yes | Dataset to export, e.g. `production` |
| `--sanity-token` | `SANITY_TOKEN` | yes | Sanity API token with read access (**secret**) |
| `--s3-bucket` | `S3_BUCKET` | yes | Bucket name |
| `--s3-region` | `S3_REGION` | yes | Region, e.g. `nbg1` for Hetzner Nuremberg |
| `--s3-endpoint` | `S3_ENDPOINT` | yes | S3 endpoint, e.g. `nbg1.your-objectstorage.com` (`https://` is optional) |
| `--s3-prefix` | `S3_PREFIX` | yes | "Folder" inside the bucket, **without** a trailing `/`, e.g. `sanity-backup` |
| `--s3-access-key` | `S3_ACCESS_KEY` | yes | S3 access key |
| `--s3-secret-key` | `S3_SECRET_KEY` | yes | S3 secret key (**secret**) |
| `--healthcheck-url` | `HEALTHCHECK_URL` | no | Sends a POST request after a successful backup, see [Healthcheck](#healthcheck) (**secret**) |

Run `cargo run -- --help` to see all options. Secret values are never shown in
`--help` or in the program's output.

### Local setup

Copy the example file and fill in your values (`.env` is ignored by git):

```
cp .env.example .env
```

Then run:

```
cargo run
```

On a server, don't use a `.env` file: set the same variables as real environment
variables (see [Deploying to Coolify](#deploying-to-coolify)). A missing `.env`
file is ignored.

### Exit codes

| Code | Meaning |
|---|---|
| `0` | Backup exported and uploaded |
| `1` | Something failed. The error and its cause are printed, e.g. `Error: Failed to upload file to S3` + `Caused by: ...` |

Schedulers (cron, Coolify) use the exit code to decide whether a run failed.

### Healthcheck

Set `HEALTHCHECK_URL` to get alerted when backups **stop** happening, not just
when they fail: the monitoring service expects a ping on schedule and alerts you
if it doesn't arrive (e.g. the server is down or the scheduled task was removed).

| Service | URL format |
|---|---|
| [healthchecks.io](https://healthchecks.io) | `https://hc-ping.com/<check-uuid>` |
| [Better Stack heartbeats](https://betterstack.com/docs/uptime/cron-and-heartbeat-monitor/) | `https://uptime.betterstack.com/api/v1/heartbeat/<heartbeat-token>` |

Any other service that accepts a POST request works too.

How it behaves:
- The ping is sent **only after a fully successful run** (export, upload, local
  cleanup). A failed backup sends no ping, so the service alerts after its grace
  period.
- If `HEALTHCHECK_URL` is not set or empty, the ping is skipped.
- If the ping itself fails (network error, timeout after 10 s, non-2xx answer),
  a warning is logged and the program still exits with `0`. The backup is safe
  on S3, and the service will alert on the missing ping anyway.
- The URL contains a secret token. It's hidden in `--help` and never logged.

Set the check's schedule/period in the service to match your backup schedule
(e.g. daily), with some grace time for the backup to run.

### Logging

Logs are written with [`tracing`](https://docs.rs/tracing). The default level is
`info`. For more detail, including logs from the HTTP and S3 libraries:

```
RUST_LOG=debug cargo run
```

## Docker

The `Dockerfile` uses a two-stage build:

1. **Builder** (`rust:1-alpine`): compiles a static Linux binary (musl).
2. **Runtime** (`alpine:3`): contains only the binary and CA certificates.
   The final image is about 19 MB and runs as a non-root user (`backup`) in `/tmp`.

The binary is installed as `/usr/local/bin/sanity-backup`.

`.dockerignore` keeps `.env`, `target/`, export files and `.git` out of the
build, so secrets never end up in the image.

### Build

```
docker build -t sanity-backup .
```

The first build takes a few minutes (all crates are compiled from scratch).

### Run a backup

The container's default command only idles (for Coolify, see below). To run a
backup, pass `sanity-backup` as the command:

```
docker run --rm --env-file .env sanity-backup sanity-backup
```

- `--env-file .env` passes your settings as environment variables.
- `--rm` deletes the container after the run.

> Images built on an Apple Silicon Mac are `arm64`. They won't run on an x86
> server. Both deployment options below build the image on the server itself,
> so this only matters if you copy an image from your Mac.

## Deploying to Coolify

The container stays running but idle (`CMD ["tail", "-f", "/dev/null"]`). A
Coolify **Scheduled Task** runs the backup inside it on a schedule.

Button names may differ slightly between Coolify versions.

1. **Push this repository** to a (private) git repository. `.env` is ignored by
   git and is never pushed.
2. **Create the application:** New resource → Application → your git
   repository. Build pack: **Dockerfile**.
3. **No domain or port needed.** It's not a web service. If Coolify asks for a
   health check, disable it.
4. **Add the environment variables** from the [Configuration](#configuration)
   table (9 required, plus `HEALTHCHECK_URL` if you use monitoring).
5. **Deploy.** The application should show as running (idle).
6. **Add a Scheduled Task** to the application:
   - Command: `sanity-backup`
   - Frequency: e.g. `0 3 * * *` (daily at 03:00; check your Coolify server's
     timezone)
7. **Test it:** run the task once manually, then check the task logs (they
   should end with `Uploaded ...` and `Deleted local file ...`) and the bucket.

Because failures exit with code `1`, Coolify marks a failed backup as a failed
task. Set up Coolify notifications for failed scheduled tasks to get alerted.

## Deploying with cron (any server)

Coolify isn't required. Any Linux server with Docker can run the backup from a
plain crontab. Each run starts a fresh container, runs one backup, and removes
the container again.

### 1. Build the image on the server

Build on the server itself, so the image matches its CPU architecture:

```
git clone <your-repo-url> sanity-backup-s3
cd sanity-backup-s3
docker build -t sanity-backup .
```

To update later: `git pull && docker build -t sanity-backup .`. The next cron
run uses the new image.

### 2. Store the settings in a protected env file

```
sudo cp .env.example /etc/sanity-backup.env
sudo nano /etc/sanity-backup.env     # fill in your values
sudo chmod 600 /etc/sanity-backup.env
```

`chmod 600` makes the file readable only by its owner, because it contains your
tokens. Keep it outside the git checkout, so it can't be committed by accident.

### 3. Test one run by hand

```
sudo docker run --rm --env-file /etc/sanity-backup.env sanity-backup sanity-backup
echo $?
```

You should see the log lines ending with `Uploaded ...`, and `echo $?` should
print `0`.

### 4. Add the cron job

Open root's crontab (root can read the env file and use Docker):

```
sudo crontab -e
```

Add one line (all on one line):

```
0 3 * * * /usr/bin/docker run --rm --env-file /etc/sanity-backup.env -e NO_COLOR=1 sanity-backup sanity-backup >> /var/log/sanity-backup.log 2>&1
```

| Part | Why |
|---|---|
| `0 3 * * *` | Every day at 03:00, in the **server's** timezone (log timestamps are UTC) |
| `/usr/bin/docker` | cron runs with a minimal `PATH`, so use the full path. Check yours with `command -v docker` |
| `--rm` | Remove the container after each run, so stopped containers don't pile up |
| `-e NO_COLOR=1` | Plain log lines without terminal color codes, readable in a log file |
| `>> /var/log/sanity-backup.log 2>&1` | Append normal output **and** errors to a log file. Without it, cron discards the output (or tries to email it) |

Don't use `-it` here: cron has no terminal, and `docker run -it` fails without one.

### 5. Check it

- After the first scheduled run: `tail -n 20 /var/log/sanity-backup.log`
- New files should show up in the bucket under your `S3_PREFIX`.

### Notes

- **Cron doesn't alert on failure.** A failed run (exit code `1`) only shows up
  in the log file. Set `HEALTHCHECK_URL` (see [Healthcheck](#healthcheck)) to be
  notified when a backup fails or doesn't run at all, for example because the
  server was down.
- **Log file growth:** the log grows by a few lines per day. For long-running
  servers, add a `logrotate` rule for `/var/log/sanity-backup.log`, or clear it
  occasionally.
- **Overlapping runs** are unlikely with a daily schedule. If you run backups
  very often, prefix the command with
  `flock -n /tmp/sanity-backup.lock` to skip a run while the previous one is still
  going.

## Retention: S3 lifecycle rule

Backups are deleted by a lifecycle rule on the bucket. This is a one-time setup,
done outside this program.

**1. Create `lifecycle.json`** (change `Days` and `Prefix` to match your setup):

```json
{
  "Rules": [
    {
      "ID": "expire-sanity-backups",
      "Status": "Enabled",
      "Filter": { "Prefix": "sanity-backup/" },
      "Expiration": { "Days": 30 }
    }
  ]
}
```

The rule's `Prefix` **must end with `/`**. Without it, the rule would also match
other "folders" whose names start the same way, e.g. `sanity-backup-old/`.

**2. Apply it to the bucket**, for example with the AWS CLI:

```
export AWS_ACCESS_KEY_ID=...
export AWS_SECRET_ACCESS_KEY=...

aws s3api put-bucket-lifecycle-configuration \
  --bucket <your-bucket> \
  --lifecycle-configuration file://lifecycle.json \
  --endpoint-url https://nbg1.your-objectstorage.com \
  --region nbg1
```

**3. Check that it's active:**

```
aws s3api get-bucket-lifecycle-configuration \
  --bucket <your-bucket> \
  --endpoint-url https://nbg1.your-objectstorage.com \
  --region nbg1
```

Notes:
- Check your Object Storage Provider's documentation for "lifecycle" to confirm the
  supported options and recommended tools (`aws`, `s3cmd`, `mc`).
- S3 applies lifecycle rules about once a day, so a backup may live slightly
  longer than `Days`. Don't test with `"Days": 0` on real backups.

## Status

Learning project. See `CLAUDE.md` for milestones and progress notes.
