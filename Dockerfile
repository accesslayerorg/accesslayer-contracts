# Reproducible release build container for AccessLayer Soroban contracts.
FROM rust:1.95.0-slim-bookworm

ARG STELLAR_CLI_VERSION=30.0.1
ARG TARGETARCH

ENV DEBIAN_FRONTEND=noninteractive \
    SOURCE_DATE_EPOCH=0 \
    TZ=UTC \
    LC_ALL=C.UTF-8 \
    LANG=C.UTF-8 \
    CARGO_INCREMENTAL=0 \
    RUSTFLAGS="--remap-path-prefix=/workspace=. --remap-path-prefix=/usr/local/cargo=/cargo -C debuginfo=0"

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    git \
    jq \
    libdbus-1-3 \
    libudev1 \
    && rm -rf /var/lib/apt/lists/*

RUN rustup target add wasm32v1-none

RUN ARCH=$(uname -m) && \
    case "$ARCH" in \
      x86_64) CLI_ARCH="x86_64-unknown-linux-gnu" ;; \
      aarch64) CLI_ARCH="aarch64-unknown-linux-gnu" ;; \
      *) echo "Unsupported architecture: $ARCH" >&2; exit 1 ;; \
    esac && \
    curl -sSfL -o /tmp/stellar.tar.gz \
      "https://github.com/stellar/stellar-cli/releases/download/v${STELLAR_CLI_VERSION}/stellar-cli-${STELLAR_CLI_VERSION}-${CLI_ARCH}.tar.gz" && \
    tar xzf /tmp/stellar.tar.gz -C /tmp stellar && \
    install -m 0755 /tmp/stellar /usr/local/bin/stellar && \
    rm -f /tmp/stellar.tar.gz /tmp/stellar && \
    stellar --version

WORKDIR /workspace
ENTRYPOINT ["/workspace/scripts/reproducible-build.sh"]
