FROM rust:1.95.0-bookworm

ARG STELLAR_CLI_VERSION=30.0.1

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates curl git jq docker.io \
    && rm -rf /var/lib/apt/lists/* \
    && rustup component add rustfmt clippy \
    && rustup target add wasm32v1-none

RUN arch="$(uname -m)" && \
    case "$arch" in \
      x86_64) cli_arch="x86_64-unknown-linux-gnu" ;; \
      aarch64) cli_arch="aarch64-unknown-linux-gnu" ;; \
      *) echo "Unsupported architecture: $arch" >&2; exit 1 ;; \
    esac && \
    curl -fsSL "https://github.com/stellar/stellar-cli/releases/download/v${STELLAR_CLI_VERSION}/stellar-cli-${STELLAR_CLI_VERSION}-${cli_arch}.tar.gz" -o /tmp/stellar.tar.gz && \
    tar -xzf /tmp/stellar.tar.gz -C /tmp stellar && \
    install -m 0755 /tmp/stellar /usr/local/bin/stellar && \
    rm -f /tmp/stellar /tmp/stellar.tar.gz

RUN useradd --create-home --shell /bin/bash vscode && \
    mkdir -p /workspace && chown -R vscode:vscode /workspace

USER vscode
WORKDIR /workspace
