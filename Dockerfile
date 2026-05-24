# syntax=docker/dockerfile:1.7
# Multi-stage Dockerfile for kcard.
# Stages: chef (cargo-chef base) -> planner -> builder -> web -> runtime (distroless).
# Build: `docker build -t kcard:dev .`

ARG RUST_VERSION=1.88
ARG NODE_VERSION=20
ARG DEBIAN_RUNTIME=gcr.io/distroless/cc-debian12:nonroot

# ---- chef: cargo-chef base ----
FROM rust:${RUST_VERSION}-bookworm AS chef
RUN cargo install cargo-chef --locked --version 0.1.71
WORKDIR /app

# ---- planner: capture dependency recipe ----
FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# ---- builder: compile workspace ----
FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN cargo build --release --bin kcard-api --bin kcard-mcp

# ---- web: build SvelteKit static bundle ----
FROM node:${NODE_VERSION}-bookworm AS web
WORKDIR /web
RUN corepack enable
COPY web/package.json web/pnpm-lock.yaml* ./
RUN pnpm install --frozen-lockfile || pnpm install
COPY web/ ./
RUN pnpm build

# ---- runtime: distroless ----
FROM ${DEBIAN_RUNTIME} AS runtime
LABEL org.opencontainers.image.title="kcard" \
      org.opencontainers.image.description="Single-user Kanban (REST + MCP) backed by Postgres." \
      org.opencontainers.image.source="https://github.com/kenhia/kcard" \
      org.opencontainers.image.licenses="MIT"
WORKDIR /app
COPY --from=builder /app/target/release/kcard-api /usr/local/bin/kcard-api
COPY --from=builder /app/target/release/kcard-mcp /usr/local/bin/kcard-mcp
COPY --from=web /web/build /app/web/build
ENV KCARD_LISTEN_ADDR=0.0.0.0:8080
EXPOSE 8080
USER nonroot
ENTRYPOINT ["/usr/local/bin/kcard-api"]
