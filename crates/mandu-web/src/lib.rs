//! Cliente Web do Mandu compilado em WebAssembly via Dioxus 0.7.

use dioxus::prelude::*;
use mandu_core::refs::ReferenceMd;
use mandu_mobile::App;
use std::collections::HashMap;

/// Prepara e processa Markdown em runtime WebAssembly utilizando a esteira Joaju
#[must_use]
pub fn prepare_markdown_pipeline_wasm(
    markdown: &str,
    references: Option<&HashMap<String, ReferenceMd>>,
) -> String {
    mandu_core::preview::prepare_markdown_pipeline(markdown, references)
}

/// Consulta referências bibliográficas do servidor Mandu via HTTP
pub async fn fetch_server_references(
    base_url: &str,
    query: Option<&str>,
    collections: Option<&[String]>,
) -> Result<Vec<ReferenceMd>, String> {
    let mut url = format!("{base_url}/api/references");
    let mut params = Vec::new();
    if let Some(q) = query.filter(|q| !q.trim().is_empty()) {
        params.push(format!("q={}", urlencoding(q)));
    }
    if let Some(cols) = collections {
        for c in cols {
            params.push(format!("collections={}", urlencoding(c)));
        }
    }
    if !params.is_empty() {
        url = format!("{url}?{}", params.join("&"));
    }

    let resp = gloo_net::http::Request::get(&url)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.ok() {
        return Err(format!("Servidor retornou status: {}", resp.status()));
    }

    resp.json::<Vec<ReferenceMd>>()
        .await
        .map_err(|e| e.to_string())
}

/// Pré-processa Markdown remotamente no servidor Mandu via HTTP
pub async fn preprocess_pipeline_remote(
    base_url: &str,
    raw_markdown: &str,
) -> Result<String, String> {
    let url = format!("{base_url}/api/pipeline/preprocess");
    let payload = serde_json::json!({ "markdown": raw_markdown });

    let resp = gloo_net::http::Request::post(&url)
        .header("content-type", "application/json")
        .json(&payload)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.ok() {
        return Err(format!("Servidor retornou status: {}", resp.status()));
    }

    #[derive(serde::Deserialize)]
    struct PreprocessResponse {
        processed: String,
    }

    let parsed = resp
        .json::<PreprocessResponse>()
        .await
        .map_err(|e| e.to_string())?;

    Ok(parsed.processed)
}

fn urlencoding(s: &str) -> String {
    s.replace(' ', "%20")
        .replace('&', "%26")
        .replace('?', "%3F")
}

/// Componente raiz da aplicação web do Mandu.
///
/// A web reaproveita o `App` do mobile: o modal de citação dela é o
/// picker em três passos do mandu-core ligado no mobile (#91), sem
/// caminho próprio de inserção.
#[component]
pub fn WebApp() -> Element {
    rsx! {
        App { initial_vault: None }
    }
}

/// Ponto de entrada de execução web no navegador
pub fn run_web() {
    dioxus::launch(WebApp);
}

/// Retorna o nome canônico do pacote web
pub fn package_name() -> &'static str {
    env!("CARGO_PKG_NAME")
}

/// Retorna a versão canônica do pacote web
pub fn package_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
