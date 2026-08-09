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

WORKDIR /app

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

# Copy binary from builder
COPY --from=builder /app/target/release/ragnarok /app/ragnarok-backend

# Create non-root user
RUN useradd -m -u 1000 ragnarok && \
    chown -R ragnarok:ragnarok /app

USER ragnarok

EXPOSE 5010

CMD ["/app/ragnarok-backend"]
