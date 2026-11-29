#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
echo "Second Brain Local — preparação para macOS"
missing=()
command -v node >/dev/null 2>&1 || missing+=("Node.js 20+")
command -v npm >/dev/null 2>&1 || missing+=("npm")
command -v rustc >/dev/null 2>&1 || missing+=("Rust (rustup)")
command -v cargo >/dev/null 2>&1 || missing+=("Cargo")
command -v xcode-select >/dev/null 2>&1 && xcode-select -p >/dev/null 2>&1 || missing+=("Xcode Command Line Tools")
if (("${#missing[@]}" > 0)); then
  echo "Dependências ausentes:"
  printf '  - %s\n' "${missing[@]}"
  echo "Instale: xcode-select --install; brew install node rustup-init; rustup-init -y"
  exit 1
fi
NODE_MAJOR="$(node -p 'Number(process.versions.node.split(".")[0])')"
if (( NODE_MAJOR < 20 )); then echo "Node.js 20+ obrigatório; detectado $(node --version)"; exit 1; fi
echo "Node: $(node --version) | Rust: $(rustc --version) | Arch: $(uname -m)"
if [[ "$(uname -m)" != "arm64" ]]; then echo "Aviso: confira se o Terminal não está usando Rosetta."; fi
npm install
npm run check
npm run build
(cd src-tauri && cargo check)
echo "Preparação concluída. Abra com: npm run tauri:dev"
echo "Para gerar .app/.dmg: npm run tauri:build"
