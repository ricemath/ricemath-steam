#!/usr/bin/env bash
# Install every tool and Rust target the gate requires. Downloads stay in this
# script so tools/gate.sh can stay offline.
set -euo pipefail
cd -- "${BASH_SOURCE[0]%/*}/../.."

export DEBIAN_FRONTEND=noninteractive
sudo apt-get update
sudo apt-get install -y gcc-aarch64-linux-gnu qemu-user build-essential clang-tidy cppcheck gcc-mingw-w64-x86-64 libffi-platypus-perl octave-dev libperl-critic-perl libtest2-suite-perl octave perltidy wine wine64

rustup target add aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu

sudo npm install --global typescript@5.9.3
js_tools="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
mkdir -p "$js_tools"
npm install --prefix "$js_tools" --no-audit --no-fund typescript@5.9.3 eslint@9.39.5 typescript-eslint@8.74.0 prettier@3.10.1 @types/node@22.20.7

python3 -m pip install --user --break-system-packages \
  ruff==0.17.6 \
  pytest==9.2.0 \
  miss_hit==0.9.44

go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
go_bin="$(go env GOPATH)/bin"
if [ -n "${GITHUB_PATH:-}" ]; then
  printf '%s\n' "$go_bin" >> "$GITHUB_PATH"
fi

cargo fetch --locked
manifests=$(grep -oE -- '--manifest-path[[:space:]]+[^[:space:]]+' tools/gate.sh | awk '{print $2}' | sort -u || true)
for manifest in $manifests; do
  cargo fetch --locked --manifest-path "$manifest"
done
