FROM rust:1-bookworm AS builder

RUN apt-get update \
    && apt-get install -y --no-install-recommends clang libclang-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Pre-build dependencies for better layer caching
COPY Cargo.toml Cargo.lock ./
RUN mkdir -p src \
    && echo 'fn main() {}' > src/main.rs \
    && cargo build --release --locked \
    && rm -rf src target/release/golden-ticket* target/release/deps/golden_ticket* target/release/.fingerprint/golden-ticket*

# Build application
COPY src ./src
RUN touch src/main.rs && cargo build --release --locked

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --uid 10001 app \
    && mkdir -p /data \
    && chown app:app /data

COPY --from=builder /app/target/release/golden-ticket /usr/local/bin/golden-ticket

ENV BIND_ADDR=0.0.0.0:3000 \
    DATABASE_PATH=/data/ticket.db

USER app
WORKDIR /data
EXPOSE 3000

ENTRYPOINT ["/usr/local/bin/golden-ticket"]
