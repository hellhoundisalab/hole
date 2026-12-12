# syntax=docker/dockerfile:1
FROM rust:1-alpine AS build
RUN apk add --no-cache musl-dev
WORKDIR /src
# dependencies first, so code changes do not rebuild them
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs \
 && cargo build --release --locked \
 && rm -rf src target/release/hole target/release/deps/hole-*
COPY src src
COPY web web
RUN cargo build --release --locked \
 && mkdir -p /out/data /out/config

FROM scratch
LABEL org.opencontainers.image.title=hole
COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY --from=build /src/target/release/hole /hole
COPY --from=build --chown=10001:10001 /out/ /
ENV HOLE_DATA_DIR=/config \
    HOLE_BIND=0.0.0.0:8080
USER 10001:10001
EXPOSE 8080
VOLUME ["/data", "/config"]
HEALTHCHECK --interval=30s --timeout=5s CMD ["/hole", "--healthcheck"]
ENTRYPOINT ["/hole"]
