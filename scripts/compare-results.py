#!/usr/bin/env python3
"""
Benchmark Results Comparison Script
Analyzes JSON benchmark results and generates comparison tables
"""

import json
import sys
from pathlib import Path
from typing import Dict, List, Any
from dataclasses import dataclass


@dataclass
class BenchmarkResult:
    """Benchmark result data structure"""
    method: str
    metric_name: str
    metric_value: float
    unit: str


def load_json_results(results_dir: Path) -> List[Dict[str, Any]]:
    """Load all JSON result files"""
    results = []

    for json_file in results_dir.glob("*.json"):
        try:
            with open(json_file, 'r') as f:
                data = json.load(f)
                results.append(data)
        except Exception as e:
            print(f"Warning: Failed to load {json_file}: {e}", file=sys.stderr)

    return results


def extract_metrics(results: List[Dict[str, Any]]) -> List[BenchmarkResult]:
    """Extract comparable metrics from results"""
    metrics = []

    for result in results:
        method = result.get('benchmark', result.get('method', 'Unknown'))

        # Common metrics
        if 'avg_query_time_ms' in result:
            metrics.append(BenchmarkResult(
                method=method,
                metric_name='Average Query Time',
                metric_value=result['avg_query_time_ms'],
                unit='ms'
            ))

        if 'precision' in result and result['precision'] is not None:
            metrics.append(BenchmarkResult(
                method=method,
                metric_name='Precision',
                metric_value=result['precision'],
                unit='%'
            ))

        if 'recall' in result and result['recall'] is not None:
            metrics.append(BenchmarkResult(
                method=method,
                metric_name='Recall',
                metric_value=result['recall'],
                unit='%'
            ))

        if 'index_size_mb' in result:
            metrics.append(BenchmarkResult(
                method=method,
                metric_name='Index Size',
                metric_value=result['index_size_mb'],
                unit='MB'
            ))

    return metrics


def generate_comparison_table(metrics: List[BenchmarkResult]) -> str:
    """Generate markdown comparison table"""
    # Group by metric name
    grouped = {}
    for metric in metrics:
        if metric.metric_name not in grouped:
            grouped[metric.metric_name] = []
        grouped[metric.metric_name].append(metric)

    output = "# Benchmark Comparison Results\n\n"

    for metric_name, metric_list in grouped.items():
        output += f"## {metric_name}\n\n"
        output += "| Method | Value | Unit |\n"
        output += "|--------|-------|------|\n"

        # Sort by value (ascending for time/size, descending for precision/recall)
        reverse = 'precision' in metric_name.lower() or 'recall' in metric_name.lower()
        sorted_metrics = sorted(metric_list, key=lambda x: x.metric_value, reverse=reverse)

        for metric in sorted_metrics:
            output += f"| {metric.method} | {metric.metric_value:.2f} | {metric.unit} |\n"

        # Highlight winner
        if sorted_metrics:
            winner = sorted_metrics[0]
            if reverse:
                output += f"\n**Best**: {winner.method} ({winner.metric_value:.2f}{winner.unit})\n\n"
            else:
                output += f"\n**Fastest/Smallest**: {winner.method} ({winner.metric_value:.2f}{winner.unit})\n\n"

    return output


def calculate_improvements(metrics: List[BenchmarkResult]) -> str:
    """Calculate improvement percentages"""
    output = "# Performance Improvements\n\n"

    # Find AST-Graph results
    ast_graph_metrics = [m for m in metrics if 'ast' in m.method.lower() or 'graph' in m.method.lower()]
    other_metrics = [m for m in metrics if m not in ast_graph_metrics]

    if not ast_graph_metrics:
        output += "No AST-Graph results found for comparison.\n"
        return output

    output += "## AST-Graph-MCP vs Baselines\n\n"

    # Group by metric type
    for ast_metric in ast_graph_metrics:
        comparable = [m for m in other_metrics if m.metric_name == ast_metric.metric_name]

        if not comparable:
            continue

        output += f"### {ast_metric.metric_name}\n\n"

        for baseline in comparable:
            if 'time' in ast_metric.metric_name.lower() or 'size' in ast_metric.metric_name.lower():
                # Lower is better
                if baseline.metric_value > 0:
                    improvement = ((baseline.metric_value - ast_metric.metric_value) / baseline.metric_value) * 100
                    output += f"- **{improvement:+.1f}%** vs {baseline.method}\n"
            else:
                # Higher is better (precision, recall)
                if baseline.metric_value > 0:
                    improvement = ((ast_metric.metric_value - baseline.metric_value) / baseline.metric_value) * 100
                    output += f"- **{improvement:+.1f}%** vs {baseline.method}\n"

        output += "\n"

    return output


def main():
    """Main comparison function"""
    # Get results directory
    script_dir = Path(__file__).parent
    results_dir = script_dir.parent / "benchmarks" / "reports"

    if not results_dir.exists():
        print(f"Error: Results directory not found: {results_dir}", file=sys.stderr)
        sys.exit(1)

    # Load results
    print("Loading benchmark results...")
    results = load_json_results(results_dir)
    print(f"Loaded {len(results)} result files")

    if not results:
        print("No results found to compare", file=sys.stderr)
        sys.exit(1)

    # Extract metrics
    metrics = extract_metrics(results)
    print(f"Extracted {len(metrics)} metrics")

    # Generate comparison table
    comparison = generate_comparison_table(metrics)

    # Calculate improvements
    improvements = calculate_improvements(metrics)

    # Write output
    output_file = results_dir / "comparison_report.md"
    with open(output_file, 'w') as f:
        f.write(comparison)
        f.write("\n")
        f.write(improvements)

    print(f"\nComparison report generated: {output_file}")

    # Print to stdout
    print("\n" + "="*60)
    print(comparison)
    print(improvements)


if __name__ == "__main__":
    main()
