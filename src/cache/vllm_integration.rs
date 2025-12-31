//! vLLM/SGLang Integration
//!
//! HTTP client for vLLM inference server with KV cache support.

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::time::Duration;

use super::kv_bridge::{CacheKey, CacheBlock};

/// vLLM inference request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceRequest {
    /// Input prompt
    pub prompt: String,
    /// Cache keys to use (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_keys: Option<Vec<CacheKey>>,
    /// Maximum tokens to generate
    pub max_tokens: usize,
    /// Temperature for sampling
    pub temperature: f32,
}

/// vLLM inference response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceResponse {
    /// Generated text
    pub text: String,
    /// New cache blocks created
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_blocks: Option<Vec<CacheBlock>>,
    /// Time to first token (ms)
    pub ttft_ms: f64,
    /// Total inference time (ms)
    pub total_time_ms: f64,
    /// Tokens generated
    pub num_tokens: usize,
}

/// vLLM client
pub struct VllmClient {
    base_url: String,
    client: reqwest::Client,
}

impl VllmClient {
    /// Create new vLLM client
    pub fn new(base_url: String) -> Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()?;

        Ok(Self { base_url, client })
    }

    /// Run inference
    pub async fn infer(&self, request: InferenceRequest) -> Result<InferenceResponse> {
        let url = format!("{}/v1/completions", self.base_url);

        // Build vLLM-compatible request
        let vllm_request = self.build_vllm_request(&request)?;

        let response = self
            .client
            .post(&url)
            .json(&vllm_request)
            .send()
            .await
            .map_err(|e| anyhow!("vLLM request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(anyhow!(
                "vLLM returned error {}: {}",
                status,
                body
            ));
        }

        let vllm_response: VllmResponse = response
            .json()
            .await
            .map_err(|e| anyhow!("Failed to parse vLLM response: {}", e))?;

        self.parse_vllm_response(vllm_response, &request)
    }

    /// Build vLLM-compatible request
    fn build_vllm_request(&self, request: &InferenceRequest) -> Result<serde_json::Value> {
        let mut req = serde_json::json!({
            "prompt": request.prompt,
            "max_tokens": request.max_tokens,
            "temperature": request.temperature,
            "stream": false,
        });

        // Add cache hints if available
        if let Some(cache_keys) = &request.cache_keys {
            let cache_hints: Vec<String> = cache_keys
                .iter()
                .map(|k| k.to_string())
                .collect();

            req["cache_config"] = serde_json::json!({
                "enable_prefix_caching": true,
                "cache_keys": cache_hints,
            });
        }

        Ok(req)
    }

    /// Parse vLLM response
    fn parse_vllm_response(
        &self,
        response: VllmResponse,
        _request: &InferenceRequest,
    ) -> Result<InferenceResponse> {
        let text = response
            .choices
            .first()
            .ok_or_else(|| anyhow!("No completion in response"))?
            .text
            .clone();

        let num_tokens = response.usage.completion_tokens;

        // Extract timing information
        let ttft_ms = response.metrics.time_to_first_token_ms.unwrap_or(0.0);
        let total_time_ms = response.metrics.total_time_ms;

        // Parse cache blocks if present
        let cache_blocks = if let Some(cache_data) = response.cache_data {
            Some(self.parse_cache_blocks(cache_data)?)
        } else {
            None
        };

        Ok(InferenceResponse {
            text,
            cache_blocks,
            ttft_ms,
            total_time_ms,
            num_tokens,
        })
    }

    /// Parse cache blocks from response
    fn parse_cache_blocks(&self, _cache_data: serde_json::Value) -> Result<Vec<CacheBlock>> {
        // TODO: Parse actual cache block data from vLLM response
        // This is a simplified version
        Ok(Vec::new())
    }

    /// Health check
    pub async fn health_check(&self) -> Result<bool> {
        let url = format!("{}/health", self.base_url);
        let response = self.client.get(&url).send().await?;
        Ok(response.status().is_success())
    }

    /// Get model info
    pub async fn get_model_info(&self) -> Result<ModelInfo> {
        let url = format!("{}/v1/models", self.base_url);
        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            return Err(anyhow!("Failed to get model info"));
        }

        let info: ModelInfoResponse = response.json().await?;
        info.data
            .first()
            .cloned()
            .ok_or_else(|| anyhow!("No model info available"))
    }
}

/// vLLM API response
#[derive(Debug, Clone, Deserialize)]
struct VllmResponse {
    choices: Vec<VllmChoice>,
    usage: VllmUsage,
    #[serde(default)]
    metrics: VllmMetrics,
    #[serde(default)]
    cache_data: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize)]
struct VllmChoice {
    text: String,
    index: usize,
    #[serde(default)]
    finish_reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct VllmUsage {
    prompt_tokens: usize,
    completion_tokens: usize,
    total_tokens: usize,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct VllmMetrics {
    #[serde(default)]
    time_to_first_token_ms: Option<f64>,
    #[serde(default)]
    total_time_ms: f64,
}

/// Model information
#[derive(Debug, Clone, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub object: String,
    pub created: i64,
    pub owned_by: String,
}

#[derive(Debug, Clone, Deserialize)]
struct ModelInfoResponse {
    data: Vec<ModelInfo>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inference_request_serialization() {
        let request = InferenceRequest {
            prompt: "test prompt".to_string(),
            cache_keys: None,
            max_tokens: 100,
            temperature: 0.7,
        };

        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("test prompt"));
    }

    #[tokio::test]
    async fn test_vllm_client_creation() {
        let client = VllmClient::new("http://localhost:8000".to_string());
        assert!(client.is_ok());
    }

    #[test]
    fn test_build_vllm_request() {
        let client = VllmClient::new("http://localhost:8000".to_string()).unwrap();
        let request = InferenceRequest {
            prompt: "test".to_string(),
            cache_keys: None,
            max_tokens: 50,
            temperature: 0.5,
        };

        let vllm_req = client.build_vllm_request(&request).unwrap();
        assert_eq!(vllm_req["prompt"], "test");
        assert_eq!(vllm_req["max_tokens"], 50);
    }
}
