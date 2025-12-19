use crate::config::keys::gemini_key;
use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Serialize, Deserialize, Debug)]
pub struct Request {
    contents: Vec<Content>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Content {
    parts: Vec<Part>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Part {
    text: String,
}

#[derive(Deserialize, Debug)]
pub struct GeminiResponse {
    candidates: Option<Vec<Candidate>>,
    #[serde(rename = "modelVersion")]
    model_version: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct Candidate {
    content: CandidateContent,
}

#[derive(Deserialize, Debug)]
pub struct CandidateContent {
    parts: Vec<Part>,
}

#[derive(Error, Debug)]
pub enum GeminiError {
    #[error("API key not found or invalid")]
    MissingApiKey,
    #[error("Request failed: {0}")]
    RequestFailed(String),
    #[error("API limit reached")]
    ApiLimitReached,
    #[error("Invalid response format")]
    InvalidResponse,
    #[error("Network error: {0}")]
    Network(String),
}

pub struct Gemini;

impl Gemini {
    pub async fn send(prompt: &str, client: &Client) -> Result<String, GeminiError> {
        let request = Request::new(prompt);

        let api_key = gemini_key();
        if api_key.is_empty() {
            return Err(GeminiError::MissingApiKey);
        }

        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent?key={}",
            api_key
        );

        let response = client
            .post(&url)
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .map_err(|e| GeminiError::Network(e.to_string()))?;

        match response.status() {
            StatusCode::OK => {
                let data: GeminiResponse = response
                    .json()
                    .await
                    .map_err(|_| GeminiError::InvalidResponse)?;

                if let Some(candidates) = data.candidates {
                    if let Some(first) = candidates.first() {
                        if let Some(part) = first.content.parts.first() {
                            return Ok(part.text.clone());
                        }
                    }
                }
                Err(GeminiError::InvalidResponse)
            }
            StatusCode::TOO_MANY_REQUESTS => Err(GeminiError::ApiLimitReached),
            status => {
                let text = response.text().await.unwrap_or_default();
                Err(GeminiError::RequestFailed(format!("{}: {}", status, text)))
            }
        }
    }
}

impl Request {
    pub fn new(prompt: &str) -> Self {
        Self {
            contents: vec![Content {
                parts: vec![Part {
                    text: prompt.to_string(),
                }],
            }],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mockito::{Matcher, mock};
    use reqwest::Client;
    use std::env;

    // Note: Add to Cargo.toml under [dev-dependencies]:
    // mockito = "1.4"

    #[test]
    fn test_request_new() {
        let request = Request::new("Hello, world!");
        assert_eq!(request.contents.len(), 1);
        assert_eq!(request.contents[0].parts.len(), 1);
        assert_eq!(request.contents[0].parts[0].text, "Hello, world!");
    }

    #[tokio::test]
    async fn test_missing_api_key() {
        unsafe {
            env::set_var("GEMINI_KEY", "");
        }
        let client = Client::new();
        let result = Gemini::send("prompt", &client).await;
        assert!(matches!(result, Err(GeminiError::MissingApiKey)));
        unsafe {
            env::remove_var("GEMINI_KEY");
        }
    }

    #[tokio::test]
    async fn test_successful_response() {
        let api_key = "fake_key";
        let mock_server_url = mockito::server_url();
        unsafe {
            env::set_var("GEMINI_KEY", api_key);
            env::set_var("GEMINI_BASE_URL", mock_server_url.trim_end_matches('/'));
        }

        let path = "/v1beta/models/gemini-2.5-flash:generateContent";
        let expected_response = r#"{
            "candidates": [
                {
                    "content": {
                        "parts": [
                            {
                                "text": "Mocked response text"
                            }
                        ]
                    }
                }
            ],
            "modelVersion": "gemini-1.5-flash-001"
        }"#;

        let _mock = mock("POST", path)
            .match_query(Matcher::Exact("key=fake_key".to_string()))
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(expected_response)
            .create();

        let client = Client::new();
        let result = Gemini::send("Test prompt", &client).await;

        assert!(matches!(result, Ok(ref s) if s == "Mocked response text"));

        unsafe {
            env::remove_var("GEMINI_KEY");
            env::remove_var("GEMINI_BASE_URL");
        }
    }

    #[tokio::test]
    async fn test_api_limit_reached() {
        let api_key = "fake_key";
        let mock_server_url = mockito::server_url();
        unsafe {
            env::set_var("GEMINI_KEY", api_key);
            env::set_var("GEMINI_BASE_URL", mock_server_url.trim_end_matches('/'));
        }

        let path = "/v1beta/models/gemini-2.5-flash:generateContent";

        let _mock = mock("POST", path)
            .match_query(Matcher::Exact("key=fake_key".to_string()))
            .with_status(429)
            .create();

        let client = Client::new();
        let result = Gemini::send("Test prompt", &client).await;

        assert!(matches!(result, Err(GeminiError::ApiLimitReached)));

        unsafe {
            env::remove_var("GEMINI_KEY");
            env::remove_var("GEMINI_BASE_URL");
        }
    }

    #[tokio::test]
    async fn test_request_failed() {
        let api_key = "fake_key";
        let mock_server_url = mockito::server_url();
        unsafe {
            env::set_var("GEMINI_KEY", api_key);
            env::set_var("GEMINI_BASE_URL", mock_server_url.trim_end_matches('/'));
        }

        let path = "/v1beta/models/gemini-2.5-flash:generateContent";
        let error_body = "Bad request body";

        let _mock = mock("POST", path)
            .match_query(Matcher::Exact("key=fake_key".to_string()))
            .with_status(400)
            .with_body(error_body)
            .create();

        let client = Client::new();
        let result = Gemini::send("Test prompt", &client).await;

        assert!(
            matches!(result, Err(GeminiError::RequestFailed(msg)) if msg.contains("400") && msg.contains(error_body))
        );

        unsafe {
            env::remove_var("GEMINI_KEY");
            env::remove_var("GEMINI_BASE_URL");
        }
    }

    #[tokio::test]
    async fn test_invalid_response_format() {
        let api_key = "fake_key";
        let mock_server_url = mockito::server_url();
        unsafe {
            env::set_var("GEMINI_KEY", api_key);
            env::set_var("GEMINI_BASE_URL", mock_server_url.trim_end_matches('/'));
        }

        let path = "/v1beta/models/gemini-2.5-flash:generateContent";
        let invalid_json = r#"{"invalid": "json"}"#;

        let _mock = mock("POST", path)
            .match_query(Matcher::Exact("key=fake_key".to_string()))
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(invalid_json)
            .create();

        let client = Client::new();
        let result = Gemini::send("Test prompt", &client).await;

        assert!(matches!(result, Err(GeminiError::InvalidResponse)));

        unsafe {
            env::remove_var("GEMINI_KEY");
            env::remove_var("GEMINI_BASE_URL");
        }
    }
}
