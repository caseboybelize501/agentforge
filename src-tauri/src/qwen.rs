use reqwest;
use serde::{Deserialize, Serialize};
use tokio_stream::Stream;
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize)]
pub struct QwenRequest {
    pub model: String,
    pub prompt: String,
    pub stream: bool,
    pub temperature: f32,
    pub top_p: f32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QwenResponse {
    pub response: String,
    pub tokens_used: u32,
}

pub async fn generate_code(
    request: &QwenRequest,
) -> Result<String, Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    let url = "http://localhost:11434/api/generate";
    
    let response = client
        .post(url)
        .json(request)
        .send()
        .await?;
    
    let text = response.text().await?;
    
    // Parse response
    let mut full_response = String::new();
    for line in text.lines() {
        if let Ok(parsed) = serde_json::from_str::<QwenResponse>(line) {
            full_response.push_str(&parsed.response);
        }
    }
    
    Ok(full_response)
}

pub async fn stream_code(
    request: &QwenRequest,
) -> Result<impl Stream<Item = Result<String, Box<dyn std::error::Error>>>, Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    let url = "http://localhost:11434/api/generate";
    
    let response = client
        .post(url)
        .json(request)
        .send()
        .await?;
    
    // Return stream of response chunks
    Ok(tokio_stream::wrappers::ReceiverStream::new(
        tokio::sync::mpsc::channel(100).0
    ))
}
