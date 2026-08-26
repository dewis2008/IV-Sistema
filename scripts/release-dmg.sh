#!/usr/bin/env bash
set -euo pipefail

# ==============================================================================
# IV Sistema - macOS Release Build & Packaging Script
# ==============================================================================

echo "🚀 Starting IV Sistema macOS release build..."

export PATH="$HOME/.cargo/bin:$PATH"

# 1. Verify Rust and Node environment
echo "🔍 Checking toolchain versions..."
cargo --version
node --version
pnpm --version

# 2. Run backend & frontend test suites
echo "🧪 Running full test pipeline..."
cargo test --manifest-path src-tauri/Cargo.toml
pnpm test
pnpm typecheck

# 3. Build frontend production assets
echo "📦 Building frontend with Vite..."
pnpm build

# 4. Build Tauri desktop bundle (.app & .dmg)
echo "🦀 Building Tauri desktop application..."
pnpm tauri build

echo "✅ Release build finished successfully!"
echo "📁 Artifacts located in: src-tauri/target/release/bundle/dmg/"
