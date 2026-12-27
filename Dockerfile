FROM rust:1.100-slim AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y pkg-config libssl-dev build-essential && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations
COPY static ./static
COPY templates ./templates
COPY .env.example .env
RUN cargo build --release

FROM debian:bookworm-slim
WORKDIR /app
RUN apt-get update && apt-get install -y ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/digital-library /app/digital-library
COPY .env.example /app/.env
COPY migrations /app/migrations
COPY static /app/static
COPY templates /app/templates
EXPOSE 3000
CMD ["./digital-library"]
