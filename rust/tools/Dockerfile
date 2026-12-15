# The toolchain for rust/: Rust (stable), c2rust and its LLVM, bear, and
# Criterion for the original C test suite. Debian trixie, LLVM 19.
FROM debian:trixie
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get -q update && apt-get -y -q install --no-install-recommends \
        build-essential clang-19 llvm-19-dev libclang-19-dev cmake bear \
        pkg-config libssl-dev git curl ca-certificates python3 \
        autoconf automake libtool libcriterion-dev \
    && rm -rf /var/lib/apt/lists/*
ENV RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo PATH=/opt/cargo/bin:$PATH
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable \
    && rustup component add clippy rustfmt
RUN LLVM_CONFIG_PATH=llvm-config-19 cargo install --locked c2rust@0.22.1 \
    && rm -rf /opt/cargo/registry /opt/cargo/git
