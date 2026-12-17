#!/usr/bin/env bash
# Builds the proxy's image for the connector's tests: `axon-postgres-proxy:connector-test` by
# default.
#
#   tests/connector-acceptance/server/build.sh [TAG]
#
# The binary is built in release mode in the Rust image, its build output and the crates it
# downloads kept in Docker volumes (a bind mount from macOS can corrupt the compiler's
# metadata), and stripped into target/connector-acceptance/image with the files of this folder.
set -euo pipefail

root="$(cd "$(dirname "$0")/../../.." && pwd)"
tag="${1:-axon-postgres-proxy:connector-test}"
context="$root/target/connector-acceptance/image"
mkdir -p "$context"

docker run --rm \
  -v "$root:$root" -w "$root" \
  -v axon-postgres-proxy-cargo:/usr/local/cargo/registry \
  -v axon-postgres-proxy-target:/target -e CARGO_TARGET_DIR=/target \
  rust:1.99-bookworm \
  sh -c "cargo build --release --locked -j ${BUILD_JOBS:-4} -p axon-postgres-proxy-server && \
    objcopy --strip-debug /target/release/axon-postgres-proxy '$context/axon-postgres-proxy'"

cp "$root/tests/connector-acceptance/server/"{Dockerfile,entrypoint.sh} "$context/"
docker build --quiet -t "$tag" "$context" >/dev/null
echo "built $tag"
