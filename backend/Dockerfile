# Multi-stage build for optimal image size
FROM rust:1.88-bookworm AS builder

WORKDIR /app

# Install dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy manifests + build script (build.rs compiles proto + bakes RAGNAROK_BUILD_DATE)
COPY Cargo.toml Cargo.lock build.rs ./
COPY proto ./proto

# Build dependencies (cached layer) — stub all declared bin targets
RUN mkdir -p src/bin && \
    echo "fn main() {}" > src/main.rs && \
    echo "fn main() {}" > src/bin/rgn.rs && \
    cargo build --release && \
    rm -rf src

# Copy source code
COPY src ./src

# Build application
RUN touch src/main.rs && \
    cargo build --release

# Runtime stage
FROM debian:bookworm-slim

WORKDIR /app

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

# Copy binary from builder
COPY --from=builder /app/target/release/ragnarok-backend /app/ragnarok-backend

# Create non-root user
RUN useradd -m -u 1000 ragnarok && \
    chown -R ragnarok:ragnarok /app

USER ragnarok

EXPOSE 5010

CMD ["/app/ragnarok-backend"]
