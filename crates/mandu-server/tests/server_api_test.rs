use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use mandu_server::{AppState, ServerConfig, create_app};
use serde_json::Value;
use std::fs;
use tempfile::tempdir;
use tower::ServiceExt;

#[tokio::test]
async fn test_health_check() {
    let tmp = tempdir().unwrap();
    let config = ServerConfig {
        vault_path: tmp.path().to_path_buf(),
        auth_logout_url: "https://auth.exemplo.com/logout".to_string(),
        ..Default::default()
    };
    let state = AppState::new(config);
    let app = create_app(state);

    let req = Request::builder()
        .uri("/health")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).expect("deve ser JSON válido");
    assert_eq!(json["status"], "ok");
}

#[tokio::test]
async fn test_config_endpoint() {
    let tmp = tempdir().unwrap();
    let config = ServerConfig {
        vault_path: tmp.path().to_path_buf(),
        auth_logout_url: "https://auth.custom.com/logout".to_string(),
        ..Default::default()
    };
    let state = AppState::new(config);
    let app = create_app(state);

    let req = Request::builder()
        .uri("/api/config")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["auth_logout_url"], "https://auth.custom.com/logout");
}

#[tokio::test]
async fn test_tree_and_notes_crud() {
    let tmp = tempdir().unwrap();
    let note1_path = tmp.path().join("nota1.md");
    fs::write(&note1_path, "# Minha Primeira Nota\nConteudo da nota").unwrap();

    let config = ServerConfig {
        vault_path: tmp.path().to_path_buf(),
        ..Default::default()
    };
    let state = AppState::new(config);
    let app = create_app(state);

    // 1. GET /api/tree
    let req = Request::builder()
        .uri("/api/tree")
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert!(!json.as_array().unwrap().is_empty());

    // 2. GET /api/notes?path=nota1.md
    let req = Request::builder()
        .uri("/api/notes?path=nota1.md")
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["relative_path"], "nota1.md");
    assert!(
        json["content"]
            .as_str()
            .unwrap()
            .contains("Minha Primeira Nota")
    );

    // 3. PUT /api/notes?path=nota_salva.md
    let req = Request::builder()
        .method("PUT")
        .uri("/api/notes?path=nota_salva.md")
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::to_vec(&serde_json::json!({
                "content": "# Nota Nova\nCriada via API"
            }))
            .unwrap(),
        ))
        .unwrap();
    let response = app.clone().oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(tmp.path().join("nota_salva.md").exists());

    // 4. Path traversal bloqueado
    let req = Request::builder()
        .uri("/api/notes?path=../../etc/passwd")
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    // 5. GET /api/search
    let req = Request::builder()
        .uri("/api/search?q=Primeira")
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    // 6. POST /api/render/joaju
    let req = Request::builder()
        .method("POST")
        .uri("/api/render/joaju")
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::to_vec(&serde_json::json!({
                "content": "A -> B"
            }))
            .unwrap(),
        ))
        .unwrap();
    let response = app.clone().oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    // 7. POST /api/ai/extract
    let req = Request::builder()
        .method("POST")
        .uri("/api/ai/extract")
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::to_vec(&serde_json::json!({
                "content": "Este é um artigo científico acadêmico avançado sobre inteligência artificial e linguística computacional."
            }))
            .unwrap(),
        ))
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert!(!json["summary"].as_str().unwrap().is_empty());
    assert!(!json["keywords"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn test_server_package_name_and_standalone() {
    assert_eq!(env!("CARGO_PKG_NAME"), "mandu-server");
}

#[tokio::test]
async fn test_package_name_helper() {
    assert_eq!(mandu_server::package_name(), "mandu-server");
}

#[tokio::test]
async fn test_references_endpoint_with_collection_filtering() {
    let tmp = tempdir().unwrap();
    let refs_dir = tmp.path().join("refs");
    fs::create_dir_all(&refs_dir).unwrap();

    let content1 = r#"---
title: "Fisiologia Respiratória"
citekey: silva2024
year: 2024
authors:
  - "Silva, João"
collections:
  - "Tese Doutorado"
---
# Nota
"#;
    let content2 = r#"---
title: "Algoritmos Distribuídos"
citekey: santos2023
year: 2023
authors:
  - "Santos, Carlos"
collections:
  - "Sistemas Distribuídos"
---
# Nota
"#;
    fs::write(refs_dir.join("silva2024.md"), content1).unwrap();
    fs::write(refs_dir.join("santos2023.md"), content2).unwrap();

    let config = ServerConfig {
        vault_path: tmp.path().to_path_buf(),
        ..Default::default()
    };
    let state = AppState::new(config);
    let app = create_app(state);

    // 1. GET /api/references (todas)
    let req = Request::builder()
        .uri("/api/references")
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json.as_array().unwrap().len(), 2);

    // 2. GET /api/references?collections=Tese%20Doutorado (filtrada)
    let req = Request::builder()
        .uri("/api/references?collections=Tese%20Doutorado")
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json.as_array().unwrap().len(), 1);
    assert_eq!(json[0]["citekey"], "silva2024");

    // 3. GET /api/references?q=santos (busca textual)
    let req = Request::builder()
        .uri("/api/references?q=santos")
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json.as_array().unwrap().len(), 1);
    assert_eq!(json[0]["citekey"], "santos2023");
}

#[tokio::test]
async fn test_pipeline_preprocess_endpoint() {
    let tmp = tempdir().unwrap();
    let refs_dir = tmp.path().join("refs");
    fs::create_dir_all(&refs_dir).unwrap();
    let ref_content = r#"---
title: "Fisiologia Respiratória"
citekey: silva2024
year: 2024
authors:
  - "Silva, João"
---
# Nota
"#;
    fs::write(refs_dir.join("silva2024.md"), ref_content).unwrap();

    let config = ServerConfig {
        vault_path: tmp.path().to_path_buf(),
        ..Default::default()
    };
    let state = AppState::new(config);
    let app = create_app(state);

    let md_input = "%%comentario%% ==realce== e citação @silva2024.";
    let req = Request::builder()
        .method("POST")
        .uri("/api/pipeline/preprocess")
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::to_vec(&serde_json::json!({
                "markdown": md_input
            }))
            .unwrap(),
        ))
        .unwrap();

    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    let out_md = json["markdown"].as_str().unwrap();

    assert!(!out_md.contains("comentario"));
    assert!(out_md.contains("<mark>realce</mark>"));
    assert!(out_md.contains("SILVA, 2024") || out_md.contains("Silva, 2024"));
}

#[tokio::test]
async fn test_mutation_references_and_preprocess_edge_cases() {
    let tmp = tempdir().unwrap();
    let config = ServerConfig {
        vault_path: tmp.path().to_path_buf(),
        ..Default::default()
    };
    let state = AppState::new(config);
    let app = create_app(state);

    // 1. Busca em cofre vazio
    let req = Request::builder()
        .uri("/api/references?q=inexistente")
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert!(json.as_array().unwrap().is_empty());

    // 2. Preprocess de Markdown vazio
    let req = Request::builder()
        .method("POST")
        .uri("/api/pipeline/preprocess")
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::to_vec(&serde_json::json!({
                "markdown": ""
            }))
            .unwrap(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["markdown"], "");

    // 3. Salvar nota bibliográfica dinamicamente e verificar indexação automática
    let note_payload = serde_json::json!({
        "content": "---\ntitle: Dinamica\ncitekey: din2025\ncollections: [Dinamicas]\n---\n# Nota\n"
    });
    let req = Request::builder()
        .method("PUT")
        .uri("/api/notes?path=refs/din2025.md")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&note_payload).unwrap()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // Consulta nota salva na API de referências
    let req = Request::builder()
        .uri("/api/references?collections=Dinamicas")
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json.as_array().unwrap().len(), 1);
    assert_eq!(json[0]["citekey"], "din2025");
}

#[tokio::test]
async fn test_references_endpoint_with_custom_references_dir() {
    let tmp = tempdir().unwrap();
    let vault_dir = tmp.path();

    // 1. Criar .mandu/config.toml com pasta customizada "bibliografia"
    let mandu_cfg_dir = vault_dir.join(".mandu");
    fs::create_dir_all(&mandu_cfg_dir).unwrap();
    fs::write(
        mandu_cfg_dir.join("config.toml"),
        "[references]\ndir = \"bibliografia\"\n",
    )
    .unwrap();

    // 2. Criar nota de referência em bibliografia/olivier2024.md
    let bib_dir = vault_dir.join("bibliografia");
    fs::create_dir_all(&bib_dir).unwrap();
    let content = r#"---
title: "Teoria da Complexidade"
ano: 2024
autores:
  - "Olivier, Marie"
---
Nota em bibliografia.
"#;
    fs::write(bib_dir.join("olivier2024.md"), content).unwrap();

    let config = ServerConfig {
        vault_path: vault_dir.to_path_buf(),
        ..Default::default()
    };
    let state = AppState::new(config);
    let app = create_app(state);

    let req = Request::builder()
        .uri("/api/references")
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json.as_array().unwrap().len(), 1);
    assert_eq!(json[0]["citekey"], "olivier2024");
    assert_eq!(json[0]["title"], "Teoria da Complexidade");
}
