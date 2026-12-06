# syntax=docker/dockerfile:1.7
# Softfern API. Build from the repository root:
#   docker build -f services/api/Dockerfile -t softfern-api .

FROM rust:1-slim-bookworm AS build
WORKDIR /src

COPY Cargo.toml Cargo.lock ./
COPY services/api ./services/api
# Documentation is embedded into the binary at compile time.
COPY content/docs ./content/docs

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p softfern-api \
    && cp target/release/softfern-api /usr/local/bin/softfern-api

# Distroless: glibc, CA certificates and a non-root user; no shell or package manager.
FROM gcr.io/distroless/cc-debian12:nonroot AS runtime

COPY --from=build /usr/local/bin/softfern-api /usr/local/bin/softfern-api

USER nonroot:nonroot
ENV API_HOST=0.0.0.0 \
    API_PORT=8080 \
    LOG_FORMAT=json \
    RUST_LOG=info
EXPOSE 8080

# The binary checks its own /api/v1/health endpoint, so no curl is needed.
HEALTHCHECK --interval=30s --timeout=5s --start-period=60s --retries=3 \
    CMD ["/usr/local/bin/softfern-api", "healthcheck"]

ENTRYPOINT ["/usr/local/bin/softfern-api"]
CMD ["serve"]
