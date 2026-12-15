# The toolchain: Rust (stable, with clippy and rustfmt) and a C compiler.
# Debian trixie.
FROM debian:trixie
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get -q update && apt-get -y -q install --no-install-recommends \
        build-essential curl ca-certificates \
    && rm -rf /var/lib/apt/lists/*
ENV RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo PATH=/opt/cargo/bin:$PATH
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable \
    && rustup component add clippy rustfmt
