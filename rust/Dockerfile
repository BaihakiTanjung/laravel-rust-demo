# Build stage — full rust image has cargo + gcc
FROM rust:1-slim-bookworm AS build
WORKDIR /usr/src/app
COPY Cargo.toml ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
 && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /usr/src/app/target/release/rust-service /app/rust-service
RUN useradd -u 10001 -m app && chown -R app /app
USER app
EXPOSE 8080
HEALTHCHECK --interval=15s --timeout=3s --start-period=5s \
  CMD curl -fsS http://127.0.0.1:8080/healthz || exit 1
CMD ["/app/rust-service"]
