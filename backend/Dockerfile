FROM docker.io/library/rust:1.89-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
# sqlx embeds the migrations at compile time.
COPY migrations ./migrations
COPY migrations_postgres ./migrations_postgres
RUN cargo build --release --locked

FROM docker.io/library/debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/ragnarok /app/ragnarok-backend
RUN useradd -m -u 1000 ragnarok && mkdir -p /app/data && chown -R ragnarok:ragnarok /app
USER ragnarok
EXPOSE 5010
CMD ["/app/ragnarok-backend"]
