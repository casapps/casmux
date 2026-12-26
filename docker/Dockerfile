FROM casjaysdev/rust:latest AS builder

ARG VERSION=devel
ARG COMMIT_ID=N/A
ARG BUILD_EPOCH=0
ARG BUILD_DATE
ARG PROJECT_ORG
ARG PROJECT_NAME

ENV VERSION=${VERSION} \
    COMMIT_ID=${COMMIT_ID} \
    BUILD_EPOCH=${BUILD_EPOCH}

WORKDIR /app
COPY . .
RUN cargo --config .cargo/release-paths.toml build --release --target x86_64-unknown-linux-musl

FROM alpine:latest

ARG PROJECT_NAME
RUN apk add --no-cache tini
COPY --from=builder /app/target/x86_64-unknown-linux-musl/release/${PROJECT_NAME} /usr/local/bin/${PROJECT_NAME}
COPY docker/rootfs/ /

ENV PROJECT_BINARY=${PROJECT_NAME}
STOPSIGNAL SIGTERM
HEALTHCHECK --interval=30s --timeout=5s --start-period=5s --retries=3 CMD /bin/sh -c '/usr/local/bin/$PROJECT_BINARY --version'
ENTRYPOINT ["tini", "-p", "SIGTERM", "--", "/usr/local/bin/entrypoint.sh"]
CMD ["/bin/sh", "-c", "exec /usr/local/bin/$PROJECT_BINARY --help"]
