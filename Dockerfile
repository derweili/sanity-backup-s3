# --- Stage 1: build a static Linux binary ---
FROM rust:1-alpine AS builder

# C build tools: some crates (aws-lc, used for TLS) include C code
RUN apk add --no-cache musl-dev

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked

# --- Stage 2: small runtime image with only the binary ---
FROM alpine:3

# Trusted certificate authorities, needed to verify https connections
RUN apk add --no-cache ca-certificates

COPY --from=builder /app/target/release/sanity-backup-rust /usr/local/bin/sanity-backup

# Don't run as root
RUN adduser -D -H backup
USER backup
WORKDIR /tmp

CMD ["sanity-backup"]
