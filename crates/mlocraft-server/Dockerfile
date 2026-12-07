# Multi-stage Docker build for MLoCraft Sync Server
FROM rust:1.99-bookworm AS builder

WORKDIR /usr/src/mlocraft
COPY . .

# Build only the mlocraft-server binary in release mode
RUN cargo build --release --locked -p mlocraft-server

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libsqlite3-0 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /usr/src/mlocraft/target/release/mlocraft-server /app/mlocraft-server

ENV PORT=8080
EXPOSE 8080

CMD ["/app/mlocraft-server"]
