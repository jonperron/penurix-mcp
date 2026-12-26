use rmcp::{ServiceExt, handler::server::wrapper::Parameters, tool, tool_handler, tool_router};
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct ListShortagesParams {
    /// Exact, case-sensitive status in French, as found in the `status` field of results,
    /// e.g. "Rupture de stock". An unknown status is an error listing the accepted values.
    /// Omit to get every status.
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<String>,
    /// Case-insensitive substring of a medical domain (French names), e.g. "cardio" matches
    /// "Cardiologie". Valid domains come from penurix_list_domains.
    #[serde(skip_serializing_if = "Option::is_none")]
    domain: Option<String>,
    /// Case-insensitive substring of the specialty name or active substance,
    /// e.g. "amoxicilline".
    #[serde(skip_serializing_if = "Option::is_none")]
    q: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct ShortageHistoryParams {
    /// Exact specialty name (drug name, strength and form), copied verbatim from the
    /// `specialty` field of a penurix_list_shortages result.
    specialty: String,
}

/// Arguments of a tool that takes none. The schema only advertises that; parsing into
/// this type is what rejects unknown arguments.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct NoArgs {}

#[derive(Clone)]
struct Penurix {
    http: reqwest::Client,
    /// None when PENURIX_API_URL is unset or blank: the server still starts and lists its tools
    /// (registries introspect it without env vars), and each tool call fails.
    base_url: Option<String>,
}

/// Input schema of a tool that takes no arguments: an object that rejects any property.
fn no_params_schema() -> std::sync::Arc<rmcp::model::JsonObject> {
    std::sync::Arc::new(serde_json::Map::from_iter([
        ("type".into(), serde_json::json!("object")),
        ("additionalProperties".into(), serde_json::json!(false)),
    ]))
}

#[tool_router]
impl Penurix {
    fn new(base_url: Option<&str>) -> Result<Self, reqwest::Error> {
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(60))
                .build()?,
            base_url: base_url
                .map(|u| u.trim().trim_end_matches('/').to_owned())
                .filter(|u| !u.is_empty()),
        })
    }

    /// GETs `path` and returns the JSON body unaltered (it carries the ANSM attribution).
    async fn get(&self, path: &str, query: &impl Serialize) -> Result<String, String> {
        let base_url = self
            .base_url
            .as_deref()
            .ok_or("PENURIX_API_URL is not set: configure it with the penurix API base URL (e.g. http://localhost:3002)")?;
        let url = format!("{base_url}{path}");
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
        title = "Search drug shortages",
        description = "Search current French drug shortages (ANSM data). Start here. Returns \
                       read-only JSON with one record per specialty at its latest known status \
                       (`specialty`, `activeSubstance`, `status`, `medicalDomains`, \
                       `updatedDate`, `availableAgainDate`) plus an `attribution` object. \
                       Filters are optional and combine with AND; an unknown `status` is an error \
                       listing the accepted values, so an empty list means no record matches. \
                       For one specialty's past statuses use penurix_shortage_history.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn penurix_list_shortages(
        &self,
        Parameters(params): Parameters<ListShortagesParams>,
    ) -> Result<String, String> {
        for (name, value) in [
            ("status", &params.status),
            ("domain", &params.domain),
            ("q", &params.q),
        ] {
            if value.as_deref().is_some_and(|v| v.trim().is_empty()) {
                return Err(format!(
                    "`{name}` is empty: omit it to skip this filter, or pass a non-empty value"
                ));
            }
        }
        self.get("/api/shortages", &params).await
    }

    #[tool(
        title = "Drug shortage history",
        description = "Get the full status history of one French drug specialty (ANSM data). \
                       Returns read-only JSON with every recorded status of that specialty, \
                       newest first, plus an `attribution` object. Needs the exact specialty \
                       name: get it from penurix_list_shortages first.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn penurix_shortage_history(
        &self,
        Parameters(params): Parameters<ShortageHistoryParams>,
    ) -> Result<String, String> {
        if params.specialty.trim().is_empty() {
            return Err(
                "`specialty` is empty: pass the exact specialty name, copied from the \
                        `specialty` field of a penurix_list_shortages result"
                    .into(),
            );
        }
        self.get("/api/shortages/history", &params).await
    }

    #[tool(
        title = "List medical domains",
        description = "List the medical domains present in current French drug shortages (ANSM \
                       data). Returns read-only JSON with a sorted list of French domain names \
                       (e.g. Cardiologie) plus an `attribution` object. Use it to choose the \
                       `domain` filter of penurix_list_shortages.",
        input_schema = no_params_schema(),
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn penurix_list_domains(&self, _: Parameters<NoArgs>) -> Result<String, String> {
        self.get("/api/shortages/domains", &()).await
    }
}

#[tool_handler(
    name = "penurix-mcp",
    instructions = "Read-only French drug shortage data from the ANSM. Start with penurix_list_shortages; use penurix_list_domains to pick a domain filter and penurix_shortage_history for one specialty's past statuses. The data belongs to the ANSM: when you present it, state the source (ANSM) and the last-update date (`updatedDate` of each record), and do not alter it or distort its meaning."
)]
impl rmcp::ServerHandler for Penurix {}

// Errors are printed to stderr by the Termination impl; stdout is the MCP channel.
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let base_url = std::env::var("PENURIX_API_URL").ok();
    Penurix::new(base_url.as_deref())?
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
        let out = Penurix::new(Some(&format!("{}/", server.uri())))
            .unwrap()
            .penurix_list_shortages(Parameters(params))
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
            specialty: "X".into(),
        };
        let out = Penurix::new(Some(&server.uri()))
            .unwrap()
            .penurix_shortage_history(Parameters(params))
            .await;
        assert_eq!(
            out,
            Err("penurix API error (HTTP 400): specialty is required".into())
        );
    }

    #[tokio::test]
    async fn unknown_status_error_reaches_the_model_with_accepted_values() {
        let server = MockServer::start().await;
        let message = r#"unknown status "rupture": expected one of "Rupture de stock""#;
        Mock::given(path("/api/shortages"))
            .and(query_param("status", "rupture"))
            .respond_with(
                ResponseTemplate::new(400).set_body_json(serde_json::json!({ "error": message })),
            )
            .expect(1)
            .mount(&server)
            .await;

        let params = ListShortagesParams {
            status: Some("rupture".into()),
            ..Default::default()
        };
        let out = Penurix::new(Some(&server.uri()))
            .unwrap()
            .penurix_list_shortages(Parameters(params))
            .await;
        assert_eq!(out, Err(format!("penurix API error (HTTP 400): {message}")));
    }

    #[tokio::test]
    async fn missing_api_url_becomes_tool_error() {
        for url in [None, Some(""), Some(" ")] {
            let out = Penurix::new(url)
                .unwrap()
                .penurix_list_domains(Parameters(NoArgs {}))
                .await;
            assert!(out.unwrap_err().contains("PENURIX_API_URL is not set"));
        }
    }

    #[test]
    fn no_argument_tool_rejects_any_argument() {
        assert!(serde_json::from_value::<NoArgs>(serde_json::json!({})).is_ok());
        assert!(serde_json::from_value::<NoArgs>(serde_json::json!({"x": 1})).is_err());
    }

    #[test]
    fn misspelled_arguments_are_rejected() {
        let error = serde_json::from_value::<ListShortagesParams>(
            serde_json::json!({"statut": "Rupture de stock"}),
        )
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("statut") && error.contains("`status`"),
            "{error}"
        );
        assert!(
            serde_json::from_value::<ShortageHistoryParams>(
                serde_json::json!({"specialty": "X", "x": 1})
            )
            .is_err()
        );
    }

    #[tokio::test]
    async fn empty_specialty_is_rejected_with_guidance() {
        let params = ShortageHistoryParams {
            specialty: " ".into(),
        };
        let out = Penurix::new(Some("http://unused"))
            .unwrap()
            .penurix_shortage_history(Parameters(params))
            .await;
        assert!(out.unwrap_err().contains("penurix_list_shortages"));
    }
}
