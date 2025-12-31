#!/bin/bash
set -e

# AST-Graph-MCP Development Server
# Local development environment with hot-reload

echo "🚀 Starting AST-Graph-MCP Development Server"
echo "=============================================="

# Colors for output
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# Configuration
GRAPH_DB_PATH="${GRAPH_DB_PATH:-./.ast-graph/db}"
RUST_LOG="${RUST_LOG:-debug}"
WORKSPACE_PATH="${WORKSPACE_PATH:-$(pwd)}"

# Function to check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Check prerequisites
echo -e "${YELLOW}📋 Checking prerequisites...${NC}"

if ! command_exists cargo; then
    echo -e "${RED}❌ Cargo not found. Please install Rust: https://rustup.rs/${NC}"
    exit 1
fi

if ! command_exists cargo-watch; then
    echo -e "${YELLOW}⚠️  cargo-watch not found. Installing...${NC}"
    cargo install cargo-watch
fi

# Create database directory
echo -e "${YELLOW}📁 Creating database directory...${NC}"
mkdir -p "$GRAPH_DB_PATH"

# Clean previous build artifacts (optional)
if [ "$1" = "--clean" ]; then
    echo -e "${YELLOW}🧹 Cleaning build artifacts...${NC}"
    cargo clean
fi

# Export environment variables
export GRAPH_DB_PATH
export RUST_LOG
export WORKSPACE_PATH

echo ""
echo -e "${GREEN}✅ Prerequisites checked${NC}"
echo -e "${GREEN}📊 Environment:${NC}"
echo -e "   GRAPH_DB_PATH: $GRAPH_DB_PATH"
echo -e "   RUST_LOG: $RUST_LOG"
echo -e "   WORKSPACE_PATH: $WORKSPACE_PATH"
echo ""

# Start development server with hot reload
echo -e "${GREEN}🔄 Starting development server with hot-reload...${NC}"
echo -e "${YELLOW}Press Ctrl+C to stop${NC}"
echo ""

# Run with cargo-watch for automatic recompilation
cargo watch \
    --clear \
    --watch src \
    --watch Cargo.toml \
    --shell 'cargo run --bin ast-graph-mcp -- --port 3000 --workspace "$WORKSPACE_PATH"' \
    --delay 2

# Trap cleanup
trap cleanup EXIT

cleanup() {
    echo ""
    echo -e "${YELLOW}🛑 Shutting down development server...${NC}"
    # Kill any running processes
    pkill -f "ast-graph-mcp" || true
    echo -e "${GREEN}✅ Server stopped${NC}"
}
