//! Any OpenAI-compatible Chat Completions API: OpenAI, hosted open models, or a local server.
//!
//! The intelligence is borrowed. We only hold the reference.

use std::net::IpAddr;
use std::time::Duration;

use reqwest::Url;
use reqwest::blocking::Client;
use serde_json::{Value, json};

use chatgpt_core::{Message, Model, Unverified};

/// A remote model behind an OpenAI-compatible API.
pub struct OpenAiCompatible {
    client: Client,
    endpoint: Url,
    host: String,
    model: String,
    api_key: Option<String>,
}

/// API keys found in the environment.
#[derive(Default)]
pub struct Keys {
    /// `LLM_API_KEY`: sent to whatever `--base-url` points at.
    pub llm: Option<String>,
    /// `OPENAI_API_KEY`: only ever sent to api.openai.com.
    pub openai: Option<String>,
}

impl OpenAiCompatible {
    /// Sets up a provider. `Ok(None)` means there is no key, so we go offline.
    ///
    /// # Errors
    ///
    /// On a malformed URL, plain HTTP to a remote host, or a key without a model.
    pub fn connect(
        base_url: &str,
        model: Option<String>,
        keys: Keys,
    ) -> Result<Option<Self>, String> {
        let url = Url::parse(base_url).map_err(|e| format!("invalid --base-url: {e}"))?;
        let host = url.host_str().unwrap_or_default().to_owned();
        if !matches!(url.scheme(), "http" | "https") || host.is_empty() {
            return Err("--base-url must be an http(s) URL".into());
        }
        if !url.username().is_empty() || url.password().is_some() {
            return Err("--base-url must not contain credentials; use LLM_API_KEY".into());
        }

        let local = is_local(&host);
        if url.scheme() == "http" && !local {
            return Err(
                "refusing to send your conversation over plain HTTP to a remote host; use https"
                    .into(),
            );
        }

        let api_key = keys.llm.or(if host == "api.openai.com" {
            keys.openai
        } else {
            None
        });
        if api_key.is_none() && !local {
            return Ok(None);
        }
        let Some(model) = model.filter(|m| !m.trim().is_empty()) else {
            return Err("no model selected; set LLM_MODEL or pass --model with a model ID your provider supports".into());
        };

        let endpoint = Url::parse(&format!(
            "{}/chat/completions",
            base_url.trim_end_matches('/')
        ))
        .map_err(|e| format!("invalid --base-url: {e}"))?;
        let client = Client::builder()
            .timeout(Duration::from_secs(180))
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(concat!("chatgpt-rs/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| e.to_string())?;

        Ok(Some(Self {
            client,
            endpoint,
            host,
            model,
            api_key,
        }))
    }

    /// "model via host", for the banner.
    pub fn describe(&self) -> String {
        format!("{} via {}", self.model, self.host)
    }
}

impl Model for OpenAiCompatible {
    fn complete(&mut self, messages: &[Message]) -> Result<Unverified<String>, String> {
        let mut request = self
            .client
            .post(self.endpoint.clone())
            .json(&json!({ "model": self.model, "messages": messages }));
        if let Some(key) = &self.api_key {
            request = request.bearer_auth(key);
        }

        let response = request.send().map_err(|e| format!("request failed: {e}"))?;
        let status = response.status();
        let body: Value = response.json().unwrap_or(Value::Null);

        if !status.is_success() {
            let detail = body["error"]["message"]
                .as_str()
                .map(|m| format!(": {}", m.chars().take(300).collect::<String>()))
                .unwrap_or_default();
            return Err(format!("provider returned {status}{detail}"));
        }

        body["choices"][0]["message"]["content"]
            .as_str()
            .map(|text| Unverified::new(text.to_owned()))
            .ok_or_else(|| "provider returned no text".to_owned())
    }
}

fn is_local(host: &str) -> bool {
    host == "localhost"
        || host
            .trim_matches(|c| c == '[' || c == ']')
            .parse::<IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(k: &str) -> Option<String> {
        Some(k.to_owned())
    }

    #[test]
    fn no_key_means_offline() {
        let p =
            OpenAiCompatible::connect("https://api.openai.com/v1", None, Keys::default()).unwrap();
        assert!(p.is_none());
    }

    #[test]
    fn openai_key_stays_with_openai() {
        let keys = Keys {
            llm: None,
            openai: key("sk-test"),
        };
        let p =
            OpenAiCompatible::connect("https://example.com/v1", Some("m".into()), keys).unwrap();
        assert!(
            p.is_none(),
            "an OpenAI key must not be sent to another host"
        );
    }

    #[test]
    fn key_without_model_is_an_error() {
        let keys = Keys {
            llm: key("k"),
            openai: None,
        };
        assert!(OpenAiCompatible::connect("https://example.com/v1", None, keys).is_err());
    }

    #[test]
    fn plain_http_only_for_localhost() {
        let keys = || Keys {
            llm: key("k"),
            openai: None,
        };
        assert!(
            OpenAiCompatible::connect("http://example.com/v1", Some("m".into()), keys()).is_err()
        );
        let local = OpenAiCompatible::connect(
            "http://127.0.0.1:11434/v1",
            Some("m".into()),
            Keys::default(),
        )
        .unwrap();
        assert_eq!(local.unwrap().describe(), "m via 127.0.0.1");
        assert!(is_local("[::1]"));
    }
}
