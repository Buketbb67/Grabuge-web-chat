FROM rust:latest as base
WORKDIR /app
ENV SQLX_OFFLINE=true

FROM base as dev
RUN cargo install cargo-watch

COPY . .

CMD ["cargo", "watch", "-x", "run"]

FROM base as builder
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim as runner
WORKDIR /app
RUN apt-get update && apt-get install -y libssl-dev ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/grabuge_backend .
CMD ["./grabuge_backend"]
