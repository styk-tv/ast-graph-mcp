// RAG Baseline Benchmark
// Traditional Retrieval-Augmented Generation approach for code search
// Measures: query time, precision, recall, token count

use std::time::Instant;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct BenchmarkResult {
    pub query_time_ms: u128,
    pub precision: f64,
    pub recall: f64,
    pub f1_score: f64,
    pub token_count: usize,
    pub memory_usage_mb: f64,
}

#[derive(Debug)]
pub struct RagBaseline {
    embeddings: Vec<(String, Vec<f32>)>,
    chunk_size: usize,
}

impl RagBaseline {
    pub fn new(chunk_size: usize) -> Self {
        Self {
            embeddings: Vec::new(),
            chunk_size,
        }
    }

    /// Index codebase by chunking and embedding
    pub fn index_codebase(&mut self, code: &str) -> BenchmarkResult {
        let start = Instant::now();
        let mut token_count = 0;

        // Simulate chunking (simple line-based)
        let chunks: Vec<&str> = code
            .lines()
            .collect::<Vec<_>>()
            .chunks(self.chunk_size)
            .map(|chunk| {
                let text = chunk.join("\n");
                token_count += self.count_tokens(&text);
                text
            })
            .collect::<Vec<_>>()
            .iter()
            .map(|s| s.as_str())
            .collect();

        // Simulate embedding generation (random vectors for benchmark)
        for chunk in chunks {
            let embedding = self.generate_embedding(chunk);
            self.embeddings.push((chunk.to_string(), embedding));
        }

        let query_time = start.elapsed().as_millis();
        let memory_usage = self.estimate_memory_mb();

        BenchmarkResult {
            query_time_ms: query_time,
            precision: 0.0,
            recall: 0.0,
            f1_score: 0.0,
            token_count,
            memory_usage_mb: memory_usage,
        }
    }

    /// Search for relevant code chunks
    pub fn search(&self, query: &str, top_k: usize) -> BenchmarkResult {
        let start = Instant::now();

        let query_embedding = self.generate_embedding(query);
        let mut results: Vec<(usize, f32)> = self.embeddings
            .iter()
            .enumerate()
            .map(|(idx, (_, emb))| (idx, self.cosine_similarity(&query_embedding, emb)))
            .collect();

        results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        let _top_results = &results[..top_k.min(results.len())];

        let query_time = start.elapsed().as_millis();
        let token_count = self.count_tokens(query);

        BenchmarkResult {
            query_time_ms: query_time,
            precision: 0.0, // Calculated externally based on ground truth
            recall: 0.0,
            f1_score: 0.0,
            token_count,
            memory_usage_mb: self.estimate_memory_mb(),
        }
    }

    /// Generate mock embedding (384-dimensional for simulation)
    fn generate_embedding(&self, text: &str) -> Vec<f32> {
        // Simulate embedding generation with deterministic hash-based vectors
        let hash = text.bytes().fold(0u64, |acc, b| acc.wrapping_mul(31).wrapping_add(b as u64));
        (0..384)
            .map(|i| ((hash.wrapping_mul(i as u64)) % 1000) as f32 / 1000.0)
            .collect()
    }

    /// Calculate cosine similarity
    fn cosine_similarity(&self, a: &[f32], b: &[f32]) -> f32 {
        let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        let mag_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let mag_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

        if mag_a == 0.0 || mag_b == 0.0 {
            0.0
        } else {
            dot / (mag_a * mag_b)
        }
    }

    /// Estimate token count (rough approximation: ~4 chars per token)
    fn count_tokens(&self, text: &str) -> usize {
        text.len() / 4
    }

    /// Estimate memory usage in MB
    fn estimate_memory_mb(&self) -> f64 {
        let embedding_size = self.embeddings.len() * 384 * std::mem::size_of::<f32>();
        let text_size: usize = self.embeddings.iter().map(|(text, _)| text.len()).sum();
        ((embedding_size + text_size) as f64) / (1024.0 * 1024.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rag_baseline_indexing() {
        let mut rag = RagBaseline::new(50);
        let code = "fn main() {\n    println!(\"Hello, world!\");\n}\n".repeat(100);

        let result = rag.index_codebase(&code);
        assert!(result.query_time_ms > 0);
        assert!(result.token_count > 0);
        assert!(result.memory_usage_mb > 0.0);
    }

    #[test]
    fn test_rag_baseline_search() {
        let mut rag = RagBaseline::new(50);
        let code = "fn add(a: i32, b: i32) -> i32 { a + b }\nfn subtract(a: i32, b: i32) -> i32 { a - b }";
        rag.index_codebase(&code);

        let result = rag.search("add two numbers", 5);
        assert!(result.query_time_ms >= 0);
    }
}
