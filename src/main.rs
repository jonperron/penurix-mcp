use rmcp::{ServiceExt, handler::server::wrapper::Parameters, tool, tool_handler, tool_router};
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Deserialize, Serialize, schemars::JsonSchema)]
struct ListShortagesParams {
    /// Exact status match, e.g. "Rupture de stock".
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<String>,
    /// Case-insensitive substring of a medical domain, e.g. "cardio".
    #[serde(skip_serializing_if = "Option::is_none")]
    domain: Option<String>,
    /// Case-insensitive substring of the specialty name or active substance.
    #[serde(skip_serializing_if = "Option::is_none")]
    q: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, schemars::JsonSchema)]
struct ShortageHistoryParams {
    /// Exact specialty name, as returned in `specialty` by list_shortages.
    specialty: String,
}

#[derive(Clone)]
struct Penurix {
    http: reqwest::Client,
    base_url: String,
}

#[tool_router]
impl Penurix {
    fn new(base_url: &str) -> Self {
        Self {
            http: reqwest::Client::new(),
            base_url: base_url.trim_end_matches('/').to_owned(),
        }
    }

    /// GETs `path` and returns the JSON body unaltered (it carries the ANSM attribution).
    async fn get(&self, path: &str, query: &impl Serialize) -> Result<String, String> {
        let url = format!("{}{path}", self.base_url);
        let resp = self
            .http
            .get(&url)
            .query(query)
            .send()
            .await
            .map_err(|e| format!("penurix API unreachable ({url}): {e}"))?;
        let status = resp.status();
        let body = resp
            .text()
            .await
            .map_err(|e| format!("penurix API read error: {e}"))?;
        if status.is_success() {
            return Ok(body);
        }
        let message = serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|v| v["error"].as_str().map(str::to_owned))
            .unwrap_or(body);
        Err(format!(
            "penurix API error (HTTP {}): {message}",
            status.as_u16()
        ))
    }

    #[tool(
        description = "Current French drug shortages (ANSM data): latest known status per specialty. All filters optional.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn list_shortages(
        &self,
        Parameters(params): Parameters<ListShortagesParams>,
    ) -> Result<String, String> {
        self.get("/api/shortages", &params).await
    }

    #[tool(
        description = "Full status history of one drug specialty, newest first.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn shortage_history(
        &self,
        Parameters(params): Parameters<ShortageHistoryParams>,
    ) -> Result<String, String> {
        self.get("/api/shortages/history", &params).await
    }

    #[tool(
        description = "Sorted list of medical domains present in current shortages.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn list_domains(&self) -> Result<String, String> {
        self.get("/api/shortages/domains", &()).await
    }
}

#[tool_handler(
    name = "penurix-mcp",
    instructions = "Read-only access to French drug shortage data published by the ANSM. Tool results are the API's JSON, including an `attribution` object. The data belongs to the ANSM: when you reuse or present it, state the source (ANSM) and the last-update date (`updatedDate` of each record), and do not alter the data or distort its meaning."
)]
impl rmcp::ServerHandler for Penurix {}

// Errors are printed to stderr by the Termination impl; stdout is the MCP channel.
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let base_url = std::env::var("PENURIX_API_URL")
        .map_err(|_| "PENURIX_API_URL is required (e.g. http://localhost:3002)")?;
    Penurix::new(&base_url)
        .serve(rmcp::transport::stdio())
        .await?
        .waiting()
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn forwards_filters_and_passes_body_through() {
        let server = MockServer::start().await;
        let body = r#"{"attribution":{"source":"ANSM"},"items":[]}"#;
        Mock::given(method("GET"))
            .and(path("/api/shortages"))
            .and(query_param("status", "Rupture de stock"))
            .and(query_param("q", "amox"))
            .respond_with(ResponseTemplate::new(200).set_body_string(body))
            .expect(1)
            .mount(&server)
            .await;

        let params = ListShortagesParams {
            status: Some("Rupture de stock".into()),
            q: Some("amox".into()),
            ..Default::default()
        };
        let out = Penurix::new(&format!("{}/", server.uri()))
            .list_shortages(Parameters(params))
            .await;
        assert_eq!(out.as_deref(), Ok(body));
    }

    #[tokio::test]
    async fn api_error_becomes_tool_error() {
        let server = MockServer::start().await;
        Mock::given(path("/api/shortages/history"))
            .respond_with(
                ResponseTemplate::new(400).set_body_string(r#"{"error":"specialty is required"}"#),
            )
            .mount(&server)
            .await;

        let params = ShortageHistoryParams {
            specialty: String::new(),
        };
        let out = Penurix::new(&server.uri())
            .shortage_history(Parameters(params))
            .await;
        assert_eq!(
            out,
            Err("penurix API error (HTTP 400): specialty is required".into())
        );
    }
}
