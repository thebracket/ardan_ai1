FROM rust:1.86-bookworm AS builder

WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends pkg-config libsqlite3-dev ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY . .

RUN cargo build --release -p bookstore-server \
    && strip target/release/bookstore-server

FROM debian:bookworm-slim

WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libsqlite3-0 \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --home /app --create-home bookstore \
    && mkdir -p /app/data \
    && chown -R bookstore:bookstore /app

COPY --from=builder /app/target/release/bookstore-server /usr/local/bin/bookstore-server

USER bookstore

EXPOSE 3000

CMD ["bookstore-server"]
