# back-sanity-up (Rust rewrite)

Learning project: rewrite of my Sanity backup tool as a Rust CLI.

## Goal
Single static binary: export a Sanity dataset → upload to S3.
Old backups are deleted by an S3 lifecycle rule on the bucket, never by the binary.
Runs via cron/Coolify on Hetzner.

## Milestones
1. [x] CLI skeleton with clap, config from flags + env vars
2. [x] Call Sanity export API with reqwest, stream to a local file
3. [x] Upload to S3
4. [ ] Retention: S3 lifecycle rule on the bucket (one-time setup, not code)
5. [ ] Error handling (anyhow), logging (tracing), exit codes
6. [ ] Dockerfile / static build for Coolify

## Progress notes
(update after each session: what I learned, what confused me)