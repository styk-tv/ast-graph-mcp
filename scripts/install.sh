#!/bin/bash
set -e

# AST-Graph-MCP One-Command Installation
# Sets up complete development environment

echo "🚀 AST-Graph-MCP Installation"
echo "=============================="

# Colors
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
BLUE='\033[0;34m'
NC='\033[0m'

# Function to check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Function to install Rust
install_rust() {
    if ! command_exists cargo; then
        echo -e "${YELLOW}📦 Installing Rust...${NC}"
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
        source "$HOME/.cargo/env"
    else
        echo -e "${GREEN}✅ Rust already installed${NC}"
    fi
}

# Function to install Node.js dependencies
install_node_deps() {
    if command_exists npm; then
        echo -e "${YELLOW}📦 Installing Node.js dependencies...${NC}"
        npm install
    else
        echo -e "${YELLOW}⚠️  npm not found, skipping Node.js dependencies${NC}"
    fi
}

# Function to build Rust binary
build_binary() {
    echo -e "${YELLOW}🔨 Building release binary...${NC}"
    cargo build --release

    if [ $? -eq 0 ]; then
        echo -e "${GREEN}✅ Binary built successfully${NC}"
    else
        echo -e "${RED}❌ Build failed${NC}"
        exit 1
    fi
}

# Function to install development tools
install_dev_tools() {
    echo -e "${YELLOW}🛠️  Installing development tools...${NC}"

    # cargo-watch for hot reload
    if ! command_exists cargo-watch; then
        cargo install cargo-watch
    fi

    # cargo-audit for security audits
    if ! command_exists cargo-audit; then
        cargo install cargo-audit
    fi

    # hyperfine for benchmarking
    if ! command_exists hyperfine; then
        cargo install hyperfine
    fi

    echo -e "${GREEN}✅ Development tools installed${NC}"
}

# Function to setup MCP configuration
setup_mcp_config() {
    echo -e "${YELLOW}⚙️  Setting up MCP configuration...${NC}"

    # Create default .mcp.json if it doesn't exist
    if [ ! -f ".mcp.json" ]; then
        cat > .mcp.json <<EOF
{
  "server": {
    "name": "ast-tensor",
    "version": "1.0.3",
    "description": "AST-based code context and dependency analysis",
    "transport": {
      "type": "stdio"
    },
    "capabilities": {
      "resources": true,
      "tools": true,
      "prompts": true
    }
  },
  "database": {
    "path": "./.ast-graph/db"
  },
  "logging": {
    "level": "info"
  }
}
EOF
        echo -e "${GREEN}✅ Created .mcp.json${NC}"
    fi
}

# Function to create database directory
setup_database() {
    echo -e "${YELLOW}💾 Setting up database directory...${NC}"
    mkdir -p .ast-graph/db
    echo -e "${GREEN}✅ Database directory created${NC}"
}

# Function to run tests
run_tests() {
    echo -e "${YELLOW}🧪 Running tests...${NC}"
    cargo test --all-features

    if [ $? -eq 0 ]; then
        echo -e "${GREEN}✅ All tests passed${NC}"
    else
        echo -e "${RED}❌ Some tests failed${NC}"
        exit 1
    fi
}

# Function to make scripts executable
make_scripts_executable() {
    echo -e "${YELLOW}🔐 Making scripts executable...${NC}"
    chmod +x scripts/*.sh
    chmod +x bin/*.js
    echo -e "${GREEN}✅ Scripts are executable${NC}"
}

# Function to print installation summary
print_summary() {
    echo ""
    echo -e "${GREEN}=============================================${NC}"
    echo -e "${GREEN}✅ Installation Complete!${NC}"
    echo -e "${GREEN}=============================================${NC}"
    echo ""
    echo -e "${BLUE}Quick Start:${NC}"
    echo ""
    echo -e "  ${YELLOW}Start development server:${NC}"
    echo -e "    npm run dev"
    echo ""
    echo -e "  ${YELLOW}Run production server:${NC}"
    echo -e "    npm start"
    echo ""
    echo -e "  ${YELLOW}Run benchmarks:${NC}"
    echo -e "    npm run benchmark"
    echo ""
    echo -e "  ${YELLOW}Run tests:${NC}"
    echo -e "    npm test"
    echo ""
    echo -e "${BLUE}Docker:${NC}"
    echo ""
    echo -e "  ${YELLOW}Build Docker image:${NC}"
    echo -e "    docker-compose build"
    echo ""
    echo -e "  ${YELLOW}Start with Docker:${NC}"
    echo -e "    docker-compose up"
    echo ""
    echo -e "${BLUE}MCP Configuration:${NC}"
    echo ""
    echo -e "  Add to your MCP client config:"
    echo ""
    echo -e '  "ast-tensor": {'
    echo -e '    "command": "npx",'
    echo -e '    "args": ["ast-graph-mcp"]'
    echo -e '  }'
    echo ""
    echo -e "${GREEN}Happy coding! 🚀${NC}"
}

# Main installation flow
main() {
    echo -e "${BLUE}Starting installation...${NC}\n"

    # Check if running in CI
    if [ "$CI" = "true" ]; then
        echo -e "${YELLOW}Running in CI mode, skipping interactive installations${NC}"
    fi

    # Step 1: Install Rust
    install_rust

    # Step 2: Install Node.js dependencies
    install_node_deps

    # Step 3: Build binary
    build_binary

    # Step 4: Install development tools (optional)
    if [ "$1" != "--minimal" ]; then
        install_dev_tools
    fi

    # Step 5: Setup MCP configuration
    setup_mcp_config

    # Step 6: Setup database
    setup_database

    # Step 7: Make scripts executable
    make_scripts_executable

    # Step 8: Run tests (optional)
    if [ "$1" = "--with-tests" ]; then
        run_tests
    fi

    # Print summary
    print_summary
}

# Handle arguments
case "${1:-}" in
    --minimal)
        echo "Installing minimal setup (no dev tools)..."
        main --minimal
        ;;
    --with-tests)
        echo "Installing with test validation..."
        main --with-tests
        ;;
    --help)
        echo "Usage: $0 [--minimal|--with-tests|--help]"
        echo ""
        echo "Options:"
        echo "  --minimal      Install without development tools"
        echo "  --with-tests   Run tests after installation"
        echo "  --help         Show this help message"
        exit 0
        ;;
    *)
        main
        ;;
esac
