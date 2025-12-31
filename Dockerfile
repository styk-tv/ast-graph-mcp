# Multi-stage build for optimized image size
FROM rust:1.75-alpine AS builder

# Install build dependencies
RUN apk add --no-cache \
    musl-dev \
    openssl-dev \
    pkgconfig \
    git

# Create app directory
WORKDIR /usr/src/app

# Copy manifests
COPY Cargo.toml Cargo.lock ./

# Create dummy source to cache dependencies
RUN mkdir -p src && \
    echo "fn main() {}" > src/main.rs && \
    cargo build --release && \
    rm -rf src

# Copy actual source code
COPY src ./src

# Build the actual application
RUN touch src/main.rs && \
    cargo build --release --bin ast-graph-mcp && \
    strip target/release/ast-graph-mcp

# Runtime stage - minimal image
FROM alpine:3.19

# Install runtime dependencies
RUN apk add --no-cache \
    libgcc \
    ca-certificates \
    tini

# Create non-root user
RUN addgroup -g 1000 ast && \
    adduser -D -u 1000 -G ast ast

# Copy binary from builder
COPY --from=builder /usr/src/app/target/release/ast-graph-mcp /usr/local/bin/ast-graph-mcp

# Set ownership
RUN chown ast:ast /usr/local/bin/ast-graph-mcp

# Create data directory
RUN mkdir -p /data/.ast-graph && \
    chown -R ast:ast /data

# Switch to non-root user
USER ast

# Set working directory
WORKDIR /data

# Environment variables
ENV GRAPH_DB_PATH=/data/.ast-graph/db
ENV RUST_LOG=info

# Health check
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD ast-graph-mcp --version || exit 1

# Use tini for proper signal handling
ENTRYPOINT ["/sbin/tini", "--", "ast-graph-mcp"]

# Default command
CMD ["--help"]

# Labels
LABEL org.opencontainers.image.title="AST-Tensor Context Engine"
LABEL org.opencontainers.image.description="MCP Server for intelligent code context management"
LABEL org.opencontainers.image.vendor="AST-Tensor Team"
LABEL org.opencontainers.image.licenses="MIT"
LABEL org.opencontainers.image.source="https://github.com/yourusername/ast-graph-mcp"
