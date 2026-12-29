# Build stage for Rust
FROM rust:1.97.1-slim-bookworm AS rust-builder

WORKDIR /app

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Copy manifests
COPY Cargo.toml Cargo.lock ./
COPY vendor ./vendor

# Copy source code
COPY src ./src
COPY migrations ./migrations
COPY locales ./locales

# Build the application
RUN cargo build --release --locked

# Runtime stage
FROM debian:bookworm-slim

WORKDIR /app

# Install runtime dependencies. perl-base is pinned rather than upgraded with a
# bare `apt-get upgrade` so the image stays a function of this tree instead of
# mirror state: the s9pk is signed over its hash, so two builds of one commit
# must not differ. The base image ships 5.36.0-7+deb12u3, which carries 7 CVEs
# (3 critical); the fix lives only in bookworm-security, not in any base tag.
# When Debian publishes a later revision the mirror drops this one and the build
# fails loudly, which is the point: bump the pin and re-run the container scan.
# The libpam, libzstd1 and zlib1g security fixes are pinned the same way.
# ca-certificates is pinned for the same reason: 20250419~deb12u2 is the first
# bookworm revision that drops emSign ECC Root CA - G3, which Mozilla removed
# after a key compromise, along with AAA Certificate Services, which Debian
# blacklisted in the same update. Earlier revisions trust them, and reqwest
# and the Nostr relays read this store. Pinning also busts any cached layer built before that revision.
RUN apt-get update && apt-get install -y --only-upgrade \
    perl-base=5.36.0-7+deb12u4 \
    && apt-get install -y \
    ca-certificates=20250419~deb12u2 \
    libpam-modules=1.5.2-6+deb12u3 \
    libpam-modules-bin=1.5.2-6+deb12u3 \
    libpam-runtime=1.5.2-6+deb12u3 \
    libpam0g=1.5.2-6+deb12u3 \
    libpcre2-8-0 \
    libzstd1=1.5.4+dfsg2-5+deb12u1 \
    perl-base \
    zlib1g=1:1.2.13.dfsg-1+deb12u1 \
    && rm -rf /var/lib/apt/lists/*

# Copy the Rust binary from builder stage
COPY --from=rust-builder /app/target/release/canary /app/canary

# Migrations and application artifacts remain read-only to the runtime user.
# Force world-readable copies so a 0600 build-context file cannot skip startup.
COPY --from=rust-builder /app/migrations /app/migrations
RUN chmod -R a+rX /app/migrations

# Create a dedicated runtime user with owner-only application data.
RUN groupadd --gid 1000 canary \
    && useradd --uid 1000 --gid canary --create-home --shell /usr/sbin/nologin canary \
    && mkdir -p /app/data /app/logs \
    && chown canary:canary /app/data /app/logs \
    && chmod 700 /app/data /app/logs

USER canary

# Expose port
EXPOSE 3000

# Run the application
CMD ["./canary"]
