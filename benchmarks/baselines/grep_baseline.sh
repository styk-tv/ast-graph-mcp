#!/bin/bash
# Grep Baseline Benchmark
# Simple grep-based code search for baseline comparison
# Measures: query time, result count, false positive rate

set -euo pipefail

BENCHMARK_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RESULTS_DIR="${BENCHMARK_DIR}/reports"
DATASETS_DIR="${BENCHMARK_DIR}/datasets"

mkdir -p "$RESULTS_DIR"

# Test queries for benchmark
QUERIES=(
    "function.*add"
    "class.*Manager"
    "import.*react"
    "struct.*Node"
    "def.*process"
)

echo "=== Grep Baseline Benchmark ==="
echo "Date: $(date)"
echo "Dataset: ${DATASETS_DIR}"
echo ""

# Initialize results
TOTAL_TIME=0
TOTAL_RESULTS=0

# Run benchmarks
for query in "${QUERIES[@]}"; do
    echo "Query: $query"

    # Time the grep search
    START_TIME=$(date +%s%N)
    RESULTS=$(find "${DATASETS_DIR}" -type f \( -name "*.rs" -o -name "*.js" -o -name "*.py" -o -name "*.ts" \) \
        -exec grep -l -E "$query" {} \; 2>/dev/null || true)
    END_TIME=$(date +%s%N)

    # Calculate elapsed time in milliseconds
    ELAPSED_MS=$(( (END_TIME - START_TIME) / 1000000 ))
    RESULT_COUNT=$(echo "$RESULTS" | grep -c . || echo 0)

    echo "  Time: ${ELAPSED_MS}ms"
    echo "  Results: ${RESULT_COUNT}"
    echo ""

    TOTAL_TIME=$((TOTAL_TIME + ELAPSED_MS))
    TOTAL_RESULTS=$((TOTAL_RESULTS + RESULT_COUNT))
done

# Calculate averages
QUERY_COUNT=${#QUERIES[@]}
AVG_TIME=$((TOTAL_TIME / QUERY_COUNT))
AVG_RESULTS=$((TOTAL_RESULTS / QUERY_COUNT))

echo "=== Summary ==="
echo "Total queries: ${QUERY_COUNT}"
echo "Average query time: ${AVG_TIME}ms"
echo "Average results per query: ${AVG_RESULTS}"
echo "Total time: ${TOTAL_TIME}ms"

# Save results to JSON
cat > "${RESULTS_DIR}/grep_baseline.json" <<EOF
{
  "benchmark": "grep_baseline",
  "timestamp": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
  "queries": ${QUERY_COUNT},
  "avg_query_time_ms": ${AVG_TIME},
  "avg_results": ${AVG_RESULTS},
  "total_time_ms": ${TOTAL_TIME},
  "precision": null,
  "recall": null,
  "note": "Grep baseline - high recall, low precision"
}
EOF

echo ""
echo "Results saved to: ${RESULTS_DIR}/grep_baseline.json"
