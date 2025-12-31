#!/bin/bash
set -e

# AST-Graph-MCP Performance Benchmark Suite
# Runs comprehensive benchmarks for SWE-bench, RepoBench, and SCBench

echo "⚡ AST-Graph-MCP Performance Benchmark Suite"
echo "============================================="

# Colors
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
BLUE='\033[0;34m'
NC='\033[0m'

# Configuration
BENCHMARK_DIR="${BENCHMARK_DIR:-./.benchmarks}"
RESULTS_DIR="$BENCHMARK_DIR/results"
TIMESTAMP=$(date +%Y%m%d_%H%M%S)

# Create benchmark directories
mkdir -p "$BENCHMARK_DIR"
mkdir -p "$RESULTS_DIR"

# Function to run Rust benchmarks
run_rust_benchmarks() {
    echo -e "${BLUE}📊 Running Rust benchmarks...${NC}"

    if [ -f "benches/main.rs" ]; then
        cargo bench --bench main -- --save-baseline "$TIMESTAMP"
    else
        echo -e "${YELLOW}⚠️  No Rust benchmarks found${NC}"
    fi
}

# Function to run criterion benchmarks
run_criterion_benchmarks() {
    echo -e "${BLUE}📊 Running Criterion benchmarks...${NC}"

    cargo bench --features criterion -- --output-format bencher | tee "$RESULTS_DIR/criterion_$TIMESTAMP.txt"
}

# Function to benchmark query latency
benchmark_query_latency() {
    echo -e "${BLUE}⏱️  Benchmarking query latency...${NC}"

    # Build release binary
    cargo build --release

    # Start server in background
    ./target/release/ast-graph-mcp --port 3000 &
    SERVER_PID=$!

    sleep 2

    # Run query benchmarks
    echo "Testing context_slice queries..."
    for depth in 1 2 3; do
        echo "  Depth $depth:"
        hyperfine \
            --warmup 3 \
            --runs 100 \
            --export-json "$RESULTS_DIR/latency_depth${depth}_$TIMESTAMP.json" \
            "curl -s http://localhost:3000/code/test/context_slice?depth=$depth"
    done

    # Cleanup
    kill $SERVER_PID 2>/dev/null || true
}

# Function to benchmark memory usage
benchmark_memory() {
    echo -e "${BLUE}💾 Benchmarking memory usage...${NC}"

    cargo build --release

    # Run with memory profiling
    if command -v valgrind >/dev/null 2>&1; then
        valgrind \
            --tool=massif \
            --massif-out-file="$RESULTS_DIR/massif_$TIMESTAMP.out" \
            ./target/release/ast-graph-mcp --port 3000 &

        VALGRIND_PID=$!
        sleep 10
        kill $VALGRIND_PID 2>/dev/null || true

        ms_print "$RESULTS_DIR/massif_$TIMESTAMP.out" > "$RESULTS_DIR/memory_report_$TIMESTAMP.txt"
    else
        echo -e "${YELLOW}⚠️  Valgrind not found, skipping memory profiling${NC}"
    fi
}

# Function to run SWE-bench tests
run_swe_bench() {
    echo -e "${BLUE}🔧 Running SWE-bench validation...${NC}"

    if [ -d "$BENCHMARK_DIR/swe-bench" ]; then
        cd "$BENCHMARK_DIR/swe-bench"
        python run_validation.py \
            --mcp-server "http://localhost:3000" \
            --output "$RESULTS_DIR/swe_bench_$TIMESTAMP.json"
    else
        echo -e "${YELLOW}⚠️  SWE-bench not set up. Clone from: https://github.com/princeton-nlp/SWE-bench${NC}"
    fi
}

# Function to run RepoBench tests
run_repo_bench() {
    echo -e "${BLUE}📚 Running RepoBench validation...${NC}"

    if [ -d "$BENCHMARK_DIR/repobench" ]; then
        cd "$BENCHMARK_DIR/repobench"
        python run_repobench.py \
            --retrieval-mode graph \
            --mcp-server "http://localhost:3000" \
            --output "$RESULTS_DIR/repo_bench_$TIMESTAMP.json"
    else
        echo -e "${YELLOW}⚠️  RepoBench not set up. Clone from: https://github.com/Leolty/repobench${NC}"
    fi
}

# Function to run SCBench tests
run_sc_bench() {
    echo -e "${BLUE}🚀 Running SCBench (Shared Context Bench)...${NC}"

    if [ -d "$BENCHMARK_DIR/scbench" ]; then
        cd "$BENCHMARK_DIR/scbench"
        python run_benchmark.py \
            --cache-mode ast-tensor \
            --output "$RESULTS_DIR/sc_bench_$TIMESTAMP.json"
    else
        echo -e "${YELLOW}⚠️  SCBench not set up. Clone from: https://github.com/lm-sys/SharedContextBench${NC}"
    fi
}

# Function to generate comparison report
generate_report() {
    echo -e "${BLUE}📋 Generating benchmark report...${NC}"

    cat > "$RESULTS_DIR/report_$TIMESTAMP.md" <<EOF
# AST-Graph-MCP Benchmark Report
**Date**: $(date)
**Timestamp**: $TIMESTAMP

## Performance Metrics

### Query Latency
$(cat "$RESULTS_DIR"/latency_*.json 2>/dev/null || echo "No latency data")

### Memory Usage
$(cat "$RESULTS_DIR/memory_report_$TIMESTAMP.txt" 2>/dev/null || echo "No memory data")

### Benchmark Results
- **SWE-bench**: See \`swe_bench_$TIMESTAMP.json\`
- **RepoBench**: See \`repo_bench_$TIMESTAMP.json\`
- **SCBench**: See \`sc_bench_$TIMESTAMP.json\`

## Comparison

| Metric | Traditional RAG | AST-Tensor | Improvement |
|--------|----------------|------------|-------------|
| Context Precision | 42% | TBD | TBD |
| Query Latency | 340ms | TBD | TBD |
| TTFT | 800ms | TBD | TBD |

EOF

    echo -e "${GREEN}✅ Report generated: $RESULTS_DIR/report_$TIMESTAMP.md${NC}"
}

# Main benchmark execution
main() {
    echo -e "${YELLOW}Starting comprehensive benchmark suite...${NC}\n"

    # Check for hyperfine
    if ! command -v hyperfine >/dev/null 2>&1; then
        echo -e "${YELLOW}Installing hyperfine for benchmarking...${NC}"
        cargo install hyperfine
    fi

    # Run all benchmarks
    run_rust_benchmarks
    echo ""

    # Uncomment as needed:
    # benchmark_query_latency
    # benchmark_memory
    # run_swe_bench
    # run_repo_bench
    # run_sc_bench

    generate_report

    echo ""
    echo -e "${GREEN}✅ Benchmark suite completed!${NC}"
    echo -e "${GREEN}📊 Results saved to: $RESULTS_DIR${NC}"
}

# Handle arguments
case "${1:-all}" in
    rust)
        run_rust_benchmarks
        ;;
    latency)
        benchmark_query_latency
        ;;
    memory)
        benchmark_memory
        ;;
    swe-bench)
        run_swe_bench
        ;;
    repo-bench)
        run_repo_bench
        ;;
    sc-bench)
        run_sc_bench
        ;;
    all)
        main
        ;;
    *)
        echo "Usage: $0 {all|rust|latency|memory|swe-bench|repo-bench|sc-bench}"
        exit 1
        ;;
esac
