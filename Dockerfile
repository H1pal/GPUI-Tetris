FROM rust:1.89-bookworm AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY server ./server

RUN cargo build --release -p tetris-server

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/tetris-server /usr/local/bin/tetris-server

ENV TETRIS_BIND=0.0.0.0:8080 \
    TETRIS_DB=/data/tetris.db

VOLUME ["/data"]
EXPOSE 8080

CMD ["tetris-server"]
