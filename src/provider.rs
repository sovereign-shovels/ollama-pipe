use reqwest;
use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

impl ChatMessage {
    pub fn user(content: impl Into<String>) -> Self { Self { role: "user".into(), content: content.into() } }
    pub fn system(content: impl Into<String>) -> Self { Self { role: "system".into(), content: content.into() } }
}

#[derive(Debug, Clone)]
pub struct ProviderConfig {
    pub name: String,
    pub endpoint: String,
    pub api_key_env_var: Option<String>,
    pub model: String,
}

#[derive(Debug, Clone)]
pub struct Provider {
    config: ProviderConfig,
    client: reqwest::Client,
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: &'a [ChatMessage],
    #[serde(skip_serializing_if = "Option::is_none")] temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")] max_tokens: Option<u32>,
    stream: bool,
}

#[derive(Deserialize)]
struct ChatResponse { choices: Option<Vec<Choice>>, error: Option<ApiError> }
#[derive(Deserialize)]
struct Choice { message: Option<MessageContent> }
#[derive(Deserialize)]
struct MessageContent { content: Option<String> }
#[derive(Deserialize)]
struct ApiError { message: Option<String> }

impl Provider {
    pub fn new(config: ProviderConfig) -> Self { Self { config, client: reqwest::Client::new() } }
    pub fn config(&self) -> &ProviderConfig { &self.config }
    pub fn from_env(prefix: &str, defaults: Option<ProviderConfig>) -> Result<Self, Box<dyn std::error::Error>> {
        let env = |k: &str| env::var(format!("{}_{}", prefix, k)).ok();
        let def = defaults.unwrap_or(ProviderConfig { name: "local".into(), endpoint: "http://localhost:11434/v1".into(), api_key_env_var: None, model: "llama3.2".into() });
        Ok(Self::new(ProviderConfig { name: env("NAME").unwrap_or(def.name), endpoint: env("ENDPOINT").unwrap_or(def.endpoint), api_key_env_var: env("API_KEY_ENV").or(def.api_key_env_var), model: env("MODEL").unwrap_or(def.model) }))
    }
    fn api_key(&self) -> Option<String> { self.config.api_key_env_var.as_ref().and_then(|k| env::var(k).ok()) }
    pub async fn chat(&self, messages: &[ChatMessage], temperature: Option<f32>) -> Result<String, Box<dyn std::error::Error>> {
        let req = ChatRequest { model: &self.config.model, messages, temperature, max_tokens: None, stream: false };
        let mut builder = self.client.post(format!("{}/chat/completions", self.config.endpoint)).header("Content-Type", "application/json");
        if let Some(key) = self.api_key() { builder = builder.header("Authorization", format!("Bearer {}", key)); }
        let res = builder.json(&req).send().await?;
        if !res.status().is_success() { let text = res.text().await?; return Err(format!("Provider error: {}", text).into()); }
        let body: ChatResponse = res.json().await?;
        if let Some(err) = body.error { return Err(format!("Provider error: {}", err.message.unwrap_or_default()).into()); }
        let content = body.choices.and_then(|c| c.into_iter().next()).and_then(|c| c.message).and_then(|m| m.content).ok_or("Empty response from provider")?;
        Ok(content)
    }
}
