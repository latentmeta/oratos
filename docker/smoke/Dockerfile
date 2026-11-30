# Post-release install smoke tests for Linux channels:
# GitHub Release (install.sh), crates.io (cargo), PyPI (pip), npm, and Hex (mix).
# Homebrew runs on macOS or Linuxbrew, and Scoop needs Windows; neither runs here.
#
# Build and run through scripts/smoke-docker.sh.
FROM hexpm/elixir:1.17.3-erlang-27.1-debian-bookworm-20240904-slim

ENV DEBIAN_FRONTEND=noninteractive \
    RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH

RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      ca-certificates curl git python3 python3-venv nodejs npm \
      build-essential pkg-config \
 && rm -rf /var/lib/apt/lists/*

RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable \
 && rustc --version && cargo --version

WORKDIR /work
# The repository is mounted read-only at /src by scripts/smoke-docker.sh.
ENTRYPOINT ["/src/scripts/post-release.sh"]
