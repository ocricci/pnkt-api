# syntax=docker/dockerfile:1

# 1. Frontend assets (the framework's own pages, such as the welcome page)
FROM node:24-slim AS assets
WORKDIR /app
COPY package.json package-lock.json ./
# npm ci rejects the lockfile on Linux (it lacks some platform-only optional packages), so install from it instead...
RUN npm install --no-audit --no-fund
COPY . .
RUN npm run build

# 2. Release binary (migrations are compiled in)
FROM rust:1-slim-bookworm AS build
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/build \
    --mount=type=cache,target=/app/target \
    cargo build --release && cp target/release/pnkt-api /usr/local/bin/pnkt-api

# 3. Small runtime image
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libssl3 curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --home-dir /app pnkt
WORKDIR /app
COPY --from=build /usr/local/bin/pnkt-api ./pnkt-api
COPY --from=assets /app/public ./public
COPY resources/views ./resources/views
COPY docker-entrypoint.sh /usr/local/bin/docker-entrypoint
RUN mkdir -p storage/app storage/logs && chown -R pnkt:pnkt /app

ENV APP_ENV=production \
    APP_DEBUG=false \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    LOG_CHANNEL=stderr \
    DB_CONNECTION=sqlite \
    DATABASE_URL=sqlite:///app/storage/app/pnkt.sqlite?mode=rwc \
    QUEUE_CONNECTION=sync

USER pnkt
VOLUME /app/storage/app
EXPOSE 8000
HEALTHCHECK --interval=10s --timeout=3s --start-period=10s CMD curl -fs http://127.0.0.1:8000/up || exit 1
ENTRYPOINT ["docker-entrypoint"]
