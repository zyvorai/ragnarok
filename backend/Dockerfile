# Multi-stage build for optimal image size
FROM docker.io/library/rust:1.89-bookworm AS builder

WORKDIR /app

# Install dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    protobuf-compiler \
    && rm -rf /var/lib/apt/lists/*

# Copy full source (migrations needed at compile time by sqlx)
COPY Cargo.toml Cargo.lock build.rs ./
COPY proto ./proto
COPY src ./src
COPY migrations ./migrations
COPY migrations_postgres ./migrations_postgres

# Build application
RUN cargo build --release

# Runtime stage
FROM docker.io/library/debian:bookworm-slim

# Must match the KubeVirt version running in the target cluster (see
# `kubectl get kubevirt -n kubevirt -o jsonpath='{.items[0].status.observedKubeVirtVersion}'`).
# The console/VNC routes shell out to virtctl, so a missing or mismatched
# binary silently breaks VM console access.
ARG KUBEVIRT_VERSION=v1.8.4

# URL of a pre-built Linux/amd64 `zyvor-guest-agent` binary (from the sibling GuestKit repo:
# `cargo build --release --features agent --no-default-features --target x86_64-unknown-linux-musl`),
# published somewhere reachable at image-build time (internal artifact server, GH release, etc).
# Baked in at /opt/ragnarok/bin/zyvor-guest-agent and served by routes/guestkit_agent.rs for every
# VM's cloud-init to install by default. Left unset, the fetch is skipped -- VM management still
# works, guest-agent installation just won't succeed until this is provided.
ARG GUESTKIT_AGENT_URL=

WORKDIR /app

# Install runtime dependencies + virtctl (used by console.rs for serial/VNC proxying) +
# the guest agent binary (see GUESTKIT_AGENT_URL above)
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    curl \
    && curl -fsSL -o /usr/local/bin/virtctl \
       "https://github.com/kubevirt/kubevirt/releases/download/${KUBEVIRT_VERSION}/virtctl-${KUBEVIRT_VERSION}-linux-amd64" \
    && chmod +x /usr/local/bin/virtctl \
    && mkdir -p /opt/ragnarok/bin \
    && if [ -n "$GUESTKIT_AGENT_URL" ]; then \
         curl -fsSL -o /opt/ragnarok/bin/zyvor-guest-agent "$GUESTKIT_AGENT_URL" \
         && chmod +x /opt/ragnarok/bin/zyvor-guest-agent; \
       else \
         echo "GUESTKIT_AGENT_URL not set -- skipping guest agent binary bake-in"; \
       fi \
    && apt-get purge -y curl && apt-get autoremove -y \
    && rm -rf /var/lib/apt/lists/*

# Copy binary from builder
COPY --from=builder /app/target/release/ragnarok /app/ragnarok-backend

# Create non-root user
RUN useradd -m -u 1000 ragnarok && \
    chown -R ragnarok:ragnarok /app

USER ragnarok

EXPOSE 5010

CMD ["/app/ragnarok-backend"]
