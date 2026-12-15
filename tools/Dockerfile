# The toolchain: Rust (stable, with clippy and rustfmt), a C compiler and
# Criterion for the C test suite. Debian trixie.
FROM debian:trixie
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get -q update && apt-get -y -q install --no-install-recommends \
        build-essential pkg-config curl ca-certificates libcriterion-dev \
    && rm -rf /var/lib/apt/lists/*
ENV RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo PATH=/opt/cargo/bin:$PATH
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable \
    && rustup component add clippy rustfmt
