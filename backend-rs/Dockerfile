# syntax=docker/dockerfile:1.4

FROM rust:1.95-slim-bookworm AS build
# jemalloc and the TLS library compile C code.
RUN apt-get update && apt-get install -y --no-install-recommends make cmake g++ && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates/ crates/
COPY migrations/ migrations/
# The caches are not part of the image, so the binary is copied out of them.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p cyberdyne-server && \
    cp target/release/cyberdyne-server /usr/local/bin/

FROM debian:bookworm-slim AS production
# The uid owns the files already in the uploads volume: do not change it.
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && \
    rm -rf /var/lib/apt/lists/* && \
    useradd --uid 1000 --create-home appuser && \
    install -d -o appuser -g appuser /app /data/uploads
WORKDIR /app
COPY --from=build /usr/local/bin/cyberdyne-server /usr/local/bin/
COPY content/ content/
USER appuser
EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=10s --start-period=40s --retries=3 \
    CMD ["cyberdyne-server", "healthcheck"]

# Migrate, reconcile the Academy catalogue unless SEED_ACADEMY_ON_BOOT=false, then serve.
# A failed seed is logged and does not keep the API down. `exec` lets SIGTERM reach the server.
CMD ["sh", "-c", "cyberdyne-server migrate && (cyberdyne-server seed --on-boot || echo 'academy seed failed; continuing boot') && exec cyberdyne-server serve"]
