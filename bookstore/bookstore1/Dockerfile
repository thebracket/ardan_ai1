FROM rust:1.85-slim-bookworm AS builder

WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends pkg-config libsqlite3-dev ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.toml
COPY src src
COPY templates templates
COPY migrations migrations

RUN cargo build --release

FROM debian:bookworm-slim

WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libsqlite3-0 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/bookstore1 /usr/local/bin/bookstore1
COPY --from=builder /app/migrations /app/migrations
COPY --from=builder /app/templates /app/templates

ENV APP_ENV=production
ENV BIND_ADDRESS=0.0.0.0:3000
ENV DATABASE_URL=sqlite:///data/bookstore.db

EXPOSE 3000

CMD ["bookstore1"]
