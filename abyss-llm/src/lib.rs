use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::json;

pub struct OllamaClient {
    base_url: String,
    model: String,
}

impl OllamaClient {
    pub fn new(base_url: &str, model: &str) -> Self {
        Self {
            base_url: base_url.to_string(),
            model: model.to_string(),
        }
    }

    pub async fn summarize(&self, text: &str) -> Result<String> {
        let client = reqwest::Client::new();
        let prompt = format!("Summarize this financial news in one sentence like a Bloomberg terminal headline (UPPERCASE, concise): {}", text);
        
        let res = client.post(format!("{}/api/generate", self.base_url))
            .json(&json!({
                "model": self.model,
                "prompt": prompt,
                "stream": false
            }))
            .send()
            .await?
            .json::<OllamaResponse>()
            .await?;

        Ok(res.response)
    }
}

#[derive(Deserialize)]
struct OllamaResponse {
    response: String,
}
