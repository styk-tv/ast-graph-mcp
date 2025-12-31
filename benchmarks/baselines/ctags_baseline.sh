#!/bin/bash
# CTags Baseline Benchmark
# CTags-based symbol indexing for baseline comparison
# Measures: indexing time, query time, symbol resolution accuracy

set -euo pipefail

BENCHMARK_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RESULTS_DIR="${BENCHMARK_DIR}/reports"
DATASETS_DIR="${BENCHMARK_DIR}/datasets"

mkdir -p "$RESULTS_DIR"

TAGS_FILE="${RESULTS_DIR}/ctags_index"

echo "=== CTags Baseline Benchmark ==="
echo "Date: $(date)"
echo "Dataset: ${DATASETS_DIR}"
echo ""

# Check if ctags is installed
if ! command -v ctags &> /dev/null; then
    echo "Error: ctags not found. Install with: brew install ctags (macOS) or apt-get install exuberant-ctags (Linux)"
    exit 1
fi

# Phase 1: Indexing
echo "Phase 1: Indexing with CTags"
START_INDEX=$(date +%s%N)

ctags -R \
    --fields=+iaS \
    --extras=+q \
    --languages=Rust,JavaScript,Python,TypeScript \
    -f "${TAGS_FILE}" \
    "${DATASETS_DIR}" 2>/dev/null || true

END_INDEX=$(date +%s%N)
INDEX_TIME=$(( (END_INDEX - START_INDEX) / 1000000 ))

TAG_COUNT=$(wc -l < "${TAGS_FILE}" | tr -d ' ')

echo "  Indexing time: ${INDEX_TIME}ms"
echo "  Total symbols: ${TAG_COUNT}"
echo ""

# Phase 2: Symbol lookup queries
echo "Phase 2: Symbol Lookup"

SYMBOLS=(
    "main"
    "process"
    "Manager"
    "Node"
    "add"
)

TOTAL_LOOKUP_TIME=0
TOTAL_MATCHES=0

for symbol in "${SYMBOLS[@]}"; do
    echo "Searching: $symbol"

    START_LOOKUP=$(date +%s%N)
    MATCHES=$(grep -w "^${symbol}" "${TAGS_FILE}" 2>/dev/null || true)
    END_LOOKUP=$(date +%s%N)

    LOOKUP_TIME=$(( (END_LOOKUP - START_LOOKUP) / 1000000 ))
    MATCH_COUNT=$(echo "$MATCHES" | grep -c . || echo 0)

    echo "  Time: ${LOOKUP_TIME}ms"
    echo "  Matches: ${MATCH_COUNT}"
    echo ""

    TOTAL_LOOKUP_TIME=$((TOTAL_LOOKUP_TIME + LOOKUP_TIME))
    TOTAL_MATCHES=$((TOTAL_MATCHES + MATCH_COUNT))
done

# Calculate averages
QUERY_COUNT=${#SYMBOLS[@]}
AVG_LOOKUP_TIME=$((TOTAL_LOOKUP_TIME / QUERY_COUNT))
AVG_MATCHES=$((TOTAL_MATCHES / QUERY_COUNT))

# Calculate index size
INDEX_SIZE=$(wc -c < "${TAGS_FILE}")
INDEX_SIZE_MB=$(echo "scale=2; ${INDEX_SIZE} / 1048576" | bc)

echo "=== Summary ==="
echo "Indexing time: ${INDEX_TIME}ms"
echo "Index size: ${INDEX_SIZE_MB}MB"
echo "Total symbols: ${TAG_COUNT}"
echo "Average lookup time: ${AVG_LOOKUP_TIME}ms"
echo "Average matches per query: ${AVG_MATCHES}"

# Save results to JSON
cat > "${RESULTS_DIR}/ctags_baseline.json" <<EOF
{
  "benchmark": "ctags_baseline",
  "timestamp": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
  "indexing_time_ms": ${INDEX_TIME},
  "index_size_mb": ${INDEX_SIZE_MB},
  "total_symbols": ${TAG_COUNT},
  "queries": ${QUERY_COUNT},
  "avg_lookup_time_ms": ${AVG_LOOKUP_TIME},
  "avg_matches": ${AVG_MATCHES},
  "precision": null,
  "recall": null,
  "note": "CTags baseline - symbol-level indexing only"
}
EOF

echo ""
echo "Results saved to: ${RESULTS_DIR}/ctags_baseline.json"
