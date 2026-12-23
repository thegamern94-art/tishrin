use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectorTestResult {
    pub ok: bool,
    pub status: u16,
    pub message: String,
}

/// Tests a user-supplied read-only API key against the real upstream service endpoint.
pub async fn test_connector(provider: &str, api_key: &str) -> ConnectorTestResult {
    let key = api_key.trim();
    if key.is_empty() {
        return ConnectorTestResult {
            ok: false,
            status: 0,
            message: "Paste a read-only API key first".into(),
        };
    }

    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .user_agent("Tishrin/1.0 (https://github.com/tishrin)")
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            return ConnectorTestResult {
                ok: false,
                status: 0,
                message: e.to_string(),
            }
        }
    };

    let req = match provider {
        "github" => client.get("https://api.github.com/user").bearer_auth(key),
        "stripe" => client.get("https://api.stripe.com/v1/balance").basic_auth(key, Some("")),
        "polar" => client.get("https://api.polar.sh/v1/organizations/").bearer_auth(key),
        "lemonsqueezy" => client.get("https://api.lemonsqueezy.com/v1/users/me").bearer_auth(key),
        "gumroad" => client.get("https://api.gumroad.com/v2/user").query(&[("access_token", key)]),
        "deepseek" => client.get("https://api.deepseek.com/user/balance").bearer_auth(key),
        "openai" => client.get("https://api.openai.com/v1/models").bearer_auth(key),
        "linear" => client
            .post("https://api.linear.app/graphql")
            .header("Authorization", key)
            .json(&serde_json::json!({ "query": "{ viewer { name } }" })),
        "resend" => client.get("https://api.resend.com/domains").bearer_auth(key),
        "dub" => client.get("https://api.dub.co/workspaces").bearer_auth(key),
        _ => {
            return ConnectorTestResult {
                ok: true,
                status: 200,
                message: "Key saved locally (live probe not implemented for this provider yet)".into(),
            }
        }
    };

    match req.send().await {
        Ok(resp) => {
            let code = resp.status().as_u16();
            let ok = resp.status().is_success();
            let message = if ok {
                format!("Connected (HTTP {code})")
            } else {
                format!("Auth check returned HTTP {code}")
            };
            ConnectorTestResult { ok, status: code, message }
        }
        Err(e) => ConnectorTestResult {
            ok: false,
            status: 0,
            message: format!("Network error: {e}"),
        },
    }
}
