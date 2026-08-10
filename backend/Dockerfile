# Multi-stage build for optimal image size
FROM docker.io/library/rust:1.88-bookworm AS builder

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

WORKDIR /app

# Install runtime dependencies + virtctl (used by console.rs for serial/VNC proxying)
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    curl \
    && curl -fsSL -o /usr/local/bin/virtctl \
       "https://github.com/kubevirt/kubevirt/releases/download/${KUBEVIRT_VERSION}/virtctl-${KUBEVIRT_VERSION}-linux-amd64" \
    && chmod +x /usr/local/bin/virtctl \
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
