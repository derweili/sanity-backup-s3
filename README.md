# sanity-backup-rust

A small Rust CLI that backs up a Sanity dataset to S3-compatible object storage
(built for Hetzner Object Storage). It's meant to run on a schedule via cron or
Coolify.

## What it does

1. Downloads all documents of a Sanity dataset from the
   [export API](https://www.sanity.io/docs/export) (NDJSON, one document per line).
2. Saves them to a local file named `export-YYYY-MM-DD-HH-MM-SS.ndjson` (UTC).
3. Uploads that file to S3 as `<S3_PREFIX>/export-....ndjson`.
4. Deletes the local file after a successful upload.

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

Run `cargo run -- --help` to see all options. Secret values are never shown in
`--help` or in the program's output.

### Local setup

Create a `.env` file in the project folder (it's ignored by git):

```
SANITY_PROJECT_ID=abc123
SANITY_DATASET=production
SANITY_TOKEN=...
S3_BUCKET=my-backup-bucket
S3_REGION=nbg1
S3_ENDPOINT=nbg1.your-objectstorage.com
S3_PREFIX=sanity-backup
S3_ACCESS_KEY=...
S3_SECRET_KEY=...
```

Then run:

```
cargo run
```

### On the server (Coolify)

Don't use a `.env` file there. Set the same variables as environment variables
in Coolify. A missing `.env` file is ignored.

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

**2. Apply it to the bucket**, for example with the AWS CLI pointed at Hetzner:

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
- Check Hetzner's Object Storage documentation for "lifecycle" to confirm the
  supported options and recommended tools (`aws`, `s3cmd`, `mc`).
- S3 applies lifecycle rules about once a day, so a backup may live slightly
  longer than `Days`. Don't test with `"Days": 0` on real backups.

## Status

Learning project. See `CLAUDE.md` for milestones and progress notes.
