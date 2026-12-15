#!/bin/sh
#
# build-c3c.sh [PREFIX]
#
# Build the pinned c3c release from source on Debian (bookworm or trixie,
# amd64 or arm64) with Debian's LLVM 19, and install it to PREFIX (default
# /opt/c3c) with a link in /usr/local/bin. c3c is not packaged in Debian, and
# its releases have no Linux arm64 binary; the package build (the Dockerfiles
# in .github/docker) runs this first. Needs root for apt-get.
#
set -eu

C3C_VERSION=0.8.7
C3C_SHA256=c64184b324f956ebe9f5d0dc0bd508cf18f2053dec41fd4f0fb822efa872b4a3
LLVM=19
PREFIX=${1:-/opt/c3c}

apt-get -q update
apt-get -y -q install --no-install-recommends \
    ca-certificates curl cmake make \
    clang-$LLVM llvm-$LLVM-dev liblld-$LLVM-dev libpolly-$LLVM-dev \
    zlib1g-dev libzstd-dev libcurl4-openssl-dev

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
cd "$WORK"
curl -fsSL -o c3c.tar.gz "https://github.com/c3lang/c3c/archive/refs/tags/v$C3C_VERSION.tar.gz"
echo "$C3C_SHA256  c3c.tar.gz" | sha256sum -c -
tar -xzf c3c.tar.gz
cd "c3c-$C3C_VERSION"

# Point CMake at LLVM 19 directly: c3c's own version lookup rejects Debian's
# 19.1.x. Build with clang: bookworm's gcc 12 trips c3c's -Werror.
cmake -S . -B build \
    -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_C_COMPILER=clang-$LLVM -DCMAKE_CXX_COMPILER=clang++-$LLVM \
    -DLLVM_DIR=/usr/lib/llvm-$LLVM/lib/cmake/llvm \
    -DC3_LLD_DIR=/usr/lib/llvm-$LLVM/lib \
    -DC3_LLD_INCLUDE_DIR=/usr/lib/llvm-$LLVM/include
cmake --build build -j "$(nproc)"

rm -rf "$PREFIX"
mkdir -p "$PREFIX"
cp build/c3c "$PREFIX/"
cp -r build/lib "$PREFIX/"
ln -sf "$PREFIX/c3c" /usr/local/bin/c3c
c3c --version | head -1
