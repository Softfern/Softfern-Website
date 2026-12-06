//! Integration tests: real PostgreSQL, mocked GitHub.
//!
//! Set `TEST_DATABASE_URL` to a PostgreSQL URL whose user may create
//! databases (for example `postgres://postgres:postgres@localhost:5432/postgres`).
//! Each test creates and drops its own database. Without the variable the
//! tests are skipped with a message, so `cargo test` works offline.

use std::collections::HashMap;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use softfern_api::catalog::Catalog;
use softfern_api::config::Config;
use softfern_api::github::GithubClient;
use softfern_api::{build_state, db, routes, sync};
use sqlx::{Connection, Executor, PgConnection, PgPool};
use tower::ServiceExt;
use wiremock::matchers::{header as header_matcher, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const CATALOG: &str = r#"
[[applications]]
slug = "softfern-notes"
name = "Softfern Notes"
kind = "application"
status = "active"
tagline = "Notes."
description = "A notes application."
repository = "Softfern-Notes"
license = "MIT"
icon = "/apps/softfern-notes/icon.svg"
docs_path = "/docs/applications/softfern-notes"
features = ["Offline"]

[[applications.platforms]]
os = "macos"
architectures = ["x86_64", "arm64"]
minimum_version = "macOS 12"

[[applications.platforms]]
os = "linux"
architectures = ["x86_64"]

[[applications]]
slug = "softfern-missing"
name = "Softfern Missing"
kind = "application"
status = "experimental"
tagline = "Not on GitHub."
description = "Repository does not exist."
repository = "Softfern-Missing"
license = "MIT"
icon = "/missing.svg"

[[applications]]
slug = "softfern-core"
name = "Softfern Core"
kind = "library"
status = "active"
tagline = "Library."
description = "A library."
repository = "Softfern-Core"
license = "MIT"
icon = "/core.svg"
sync_releases = false
"#;

struct TestDb {
    pool: PgPool,
    admin_url: String,
    name: String,
}

impl TestDb {
    async fn create() -> Option<Self> {
        let Ok(admin_url) = std::env::var("TEST_DATABASE_URL") else {
            eprintln!("skipping integration test: TEST_DATABASE_URL is not set");
            return None;
        };
        let name = format!("softfern_test_{}", uuid::Uuid::new_v4().simple());
        let mut admin = PgConnection::connect(&admin_url)
            .await
            .expect("connect to TEST_DATABASE_URL");
        admin
            .execute(sqlx::AssertSqlSafe(format!("CREATE DATABASE {name}")))
            .await
            .expect("create test database");
        let (base, _) = admin_url.rsplit_once('/').expect("database URL has a path");
        let pool = PgPool::connect(&format!("{base}/{name}"))
            .await
            .expect("connect to test database");
        db::migrate(&pool).await.expect("migrations apply");
        Some(Self {
            pool,
            admin_url,
            name,
        })
    }

    async fn drop(self) {
        self.pool.close().await;
        if let Ok(mut admin) = PgConnection::connect(&self.admin_url).await {
            let _ = admin
                .execute(sqlx::AssertSqlSafe(format!(
                    "DROP DATABASE IF EXISTS {} WITH (FORCE)",
                    self.name
                )))
                .await;
        }
    }
}

fn config(github_url: &str, admin_token: Option<&str>) -> Config {
    let mut vars: HashMap<&str, String> = HashMap::from([
        ("DATABASE_URL", "postgres://unused/unused".to_owned()),
        ("GITHUB_API_URL", github_url.to_owned()),
        ("RATE_LIMIT_PER_MINUTE", "0".to_owned()),
    ]);
    if let Some(token) = admin_token {
        vars.insert("ADMIN_TOKEN", token.to_owned());
    }
    Config::from_lookup(|key| vars.get(key).cloned()).expect("valid test config")
}

fn sha(c: char) -> String {
    std::iter::repeat_n(c, 64).collect()
}

fn releases_fixture(server_uri: &str) -> Value {
    json!([
        {
            "id": 3, "tag_name": "v0.3.0-beta.1", "name": "Softfern Notes 0.3.0 beta 1",
            "body": "Beta with **new** sync.", "html_url": "https://github.com/Softfern/Softfern-Notes/releases/tag/v0.3.0-beta.1",
            "draft": false, "prerelease": true, "published_at": "2026-12-03T10:00:00Z", "created_at": "2026-12-03T09:00:00Z",
            "assets": []
        },
        {
            "id": 2, "tag_name": "v0.2.0", "name": "Softfern Notes v0.2.0",
            "body": "# Softfern Notes v0.2.0\n\nSecond release with folders.\n\n## Added\n- Folders",
            "html_url": "https://github.com/Softfern/Softfern-Notes/releases/tag/v0.2.0",
            "draft": false, "prerelease": false, "published_at": "2026-12-02T10:00:00Z", "created_at": "2026-12-02T09:00:00Z",
            "assets": [
                { "id": 21, "name": "softfern-notes-linux-x86_64.tar.gz", "size": 1000, "content_type": "application/gzip",
                  "browser_download_url": "https://github.com/Softfern/Softfern-Notes/releases/download/v0.2.0/softfern-notes-linux-x86_64.tar.gz",
                  "download_count": 5, "state": "uploaded" },
                { "id": 22, "name": "softfern-notes-macos-aarch64.app.zip", "size": 2000, "content_type": "application/zip",
                  "browser_download_url": "https://github.com/Softfern/Softfern-Notes/releases/download/v0.2.0/softfern-notes-macos-aarch64.app.zip",
                  "download_count": 7, "state": "uploaded", "digest": format!("sha256:{}", sha('b')) },
                { "id": 23, "name": "softfern-notes-linux-x86_64.sha256", "size": 100, "content_type": "text/plain",
                  "browser_download_url": format!("{server_uri}/download/softfern-notes-linux-x86_64.sha256"),
                  "download_count": 1, "state": "uploaded" },
                { "id": 24, "name": "softfern-notes-windows-x86_64.exe", "size": 3000, "content_type": "application/octet-stream",
                  "browser_download_url": "https://github.com/Softfern/Softfern-Notes/releases/download/v0.2.0/softfern-notes-windows-x86_64.exe",
                  "download_count": 0, "state": "starter" }
            ]
        },
        {
            "id": 1, "tag_name": "v0.1.0", "name": null, "body": "- First release.",
            "html_url": "https://github.com/Softfern/Softfern-Notes/releases/tag/v0.1.0",
            "draft": false, "prerelease": false, "published_at": "2026-12-01T10:00:00Z", "created_at": "2026-12-01T09:00:00Z",
            "assets": [
                { "id": 11, "name": "softfern-notes-linux-x86_64.tar.gz", "size": 900, "content_type": "application/gzip",
                  "browser_download_url": "https://github.com/Softfern/Softfern-Notes/releases/download/v0.1.0/softfern-notes-linux-x86_64.tar.gz",
                  "download_count": 9, "state": "uploaded" }
            ]
        },
        {
            "id": 99, "tag_name": "v9.9.9", "name": "Draft", "body": "", "html_url": "https://github.com/x",
            "draft": true, "prerelease": false, "published_at": null, "created_at": "2026-12-04T09:00:00Z", "assets": []
        }
    ])
}

async fn mount_github(server: &MockServer) {
    Mock::given(method("GET"))
        .and(path("/repos/Softfern/Softfern-Notes/releases"))
        .and(header_matcher("if-none-match", "\"etag-1\""))
        .respond_with(ResponseTemplate::new(304))
        .with_priority(1)
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/repos/Softfern/Softfern-Notes/releases"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("etag", "\"etag-1\"")
                .set_body_json(releases_fixture(&server.uri())),
        )
        .with_priority(2)
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/repos/Softfern/Softfern-Missing/releases"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({ "message": "Not Found" })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/download/softfern-notes-linux-x86_64.sha256"))
        .respond_with(ResponseTemplate::new(200).set_body_string(format!(
            "{}  softfern-notes-linux-x86_64.tar.gz\n{}  softfern-notes-linux-x86_64.AppImage\n",
            sha('a'),
            sha('c')
        )))
        .mount(server)
        .await;
}

async fn setup(test_db: &TestDb, server: &MockServer, admin_token: Option<&str>) -> Router {
    let catalog = Catalog::parse(CATALOG, "Softfern").expect("test catalog");
    db::apps::sync_catalog(&test_db.pool, &catalog, "Softfern")
        .await
        .expect("catalog sync");
    let state =
        build_state(config(&server.uri(), admin_token), test_db.pool.clone()).expect("state");
    routes::router(state)
}

async fn get(router: &Router, uri: &str) -> (StatusCode, Value) {
    let response = router
        .clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn serves_synchronised_github_data() {
    let Some(test_db) = TestDb::create().await else {
        return;
    };
    let server = MockServer::start().await;
    mount_github(&server).await;
    let router = setup(&test_db, &server, None).await;

    let github = GithubClient::new(server.uri(), None).unwrap();
    let report = sync::sync_once(&test_db.pool, &github, false)
        .await
        .unwrap();
    assert_eq!((report.updated, report.missing, report.failed), (1, 1, 0));

    // Health and readiness.
    let (status, body) = get(&router, "/api/v1/health").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
    let (status, body) = get(&router, "/api/v1/ready").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["database"], "ok");
    assert!(body["releases_synced_at"].is_string());

    // Applications: catalog order, grouped platforms, latest stable release.
    let (status, body) = get(&router, "/api/v1/apps").await;
    assert_eq!(status, StatusCode::OK);
    let apps = body["data"].as_array().unwrap();
    assert_eq!(apps.len(), 3);
    assert_eq!(apps[0]["slug"], "softfern-notes");
    assert_eq!(apps[0]["latest_release"]["tag"], "v0.2.0");
    assert_eq!(
        apps[0]["latest_release"]["summary"],
        "Second release with folders."
    );
    assert_eq!(apps[0]["platforms"][0]["os"], "linux");
    assert_eq!(
        apps[0]["platforms"][1]["architectures"],
        json!(["x86_64", "arm64"])
    );
    assert_eq!(
        apps[0]["repository"]["url"],
        "https://github.com/Softfern/Softfern-Notes"
    );
    assert!(apps[1]["latest_release"].is_null());

    let (_, body) = get(&router, "/api/v1/apps?kind=library").await;
    assert_eq!(body["data"].as_array().unwrap().len(), 1);

    let (status, body) = get(&router, "/api/v1/apps/softfern-unknown").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "not_found");
    let (status, body) = get(&router, "/api/v1/apps/Not_Valid").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["code"], "bad_request");
    let (status, _) = get(&router, "/api/v1/apps?kind=spaceship").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = get(&router, "/api/v1/apps?unknown=1").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Releases: drafts excluded, pagination, prerelease filter.
    let (_, body) = get(&router, "/api/v1/releases?per_page=1").await;
    assert_eq!(body["pagination"]["total"], 3);
    assert_eq!(body["pagination"]["total_pages"], 3);
    assert_eq!(body["data"][0]["tag"], "v0.3.0-beta.1");
    assert_eq!(body["data"][0]["prerelease"], true);
    let (_, body) = get(&router, "/api/v1/releases?prerelease=false").await;
    assert_eq!(body["pagination"]["total"], 2);
    let (status, _) = get(&router, "/api/v1/releases?per_page=500").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (_, body) = get(&router, "/api/v1/releases/softfern-notes?page=2&per_page=2").await;
    assert_eq!(body["data"][0]["tag"], "v0.1.0");
    assert_eq!(
        body["data"][0]["title"], "v0.1.0",
        "missing titles fall back to the tag"
    );
    let (status, _) = get(&router, "/api/v1/releases/softfern-unknown").await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Single release by tag or bare version, with checksums from both sources.
    let (status, body) = get(&router, "/api/v1/releases/softfern-notes/v0.2.0").await;
    assert_eq!(status, StatusCode::OK);
    let assets = body["data"]["assets"].as_array().unwrap();
    assert_eq!(
        assets.len(),
        2,
        "incomplete uploads and non-https assets are skipped"
    );
    let linux = assets.iter().find(|a| a["os"] == "linux").unwrap();
    assert_eq!(linux["sha256"], sha('a'));
    assert_eq!(linux["kind"], "archive");
    let mac = assets.iter().find(|a| a["os"] == "macos").unwrap();
    assert_eq!(mac["sha256"], sha('b'));
    assert_eq!(mac["architecture"], "arm64");
    let (status, body) = get(&router, "/api/v1/releases/softfern-notes/0.2.0").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["tag"], "v0.2.0");
    let (status, _) = get(&router, "/api/v1/releases/softfern-notes/v4.0.0").await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Downloads.
    let (_, body) = get(&router, "/api/v1/downloads").await;
    let list = body["data"].as_array().unwrap();
    assert_eq!(list[0]["release"]["tag"], "v0.2.0");
    assert_eq!(list[0]["assets"].as_array().unwrap().len(), 2);
    assert!(list[1]["release"].is_null());
    assert!(list[1]["assets"].as_array().unwrap().is_empty());
    let (_, body) = get(&router, "/api/v1/downloads/softfern-notes?os=linux").await;
    assert_eq!(body["data"]["assets"].as_array().unwrap().len(), 1);
    assert_eq!(body["data"]["other_releases"].as_array().unwrap().len(), 2);
    let (_, body) = get(&router, "/api/v1/downloads/softfern-notes?version=v0.1.0").await;
    assert_eq!(body["data"]["release"]["tag"], "v0.1.0");
    let (status, _) = get(&router, "/api/v1/downloads/softfern-notes?os=beos").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Docs, config, OpenAPI.
    let (_, body) = get(&router, "/api/v1/docs/categories").await;
    assert!(!body["data"].as_array().unwrap().is_empty());
    let (status, _) = get(&router, "/api/v1/docs?category=nope").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_, body) = get(&router, "/api/v1/config").await;
    assert_eq!(body["data"]["github"]["url"], "https://github.com/Softfern");
    assert!(body["data"]["announcement"].is_null());
    let (status, body) = get(&router, "/api/v1/openapi.json").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body["paths"]["/api/v1/apps"].is_object());

    let (status, body) = get(&router, "/api/v1/nope").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "not_found");

    test_db.drop().await;
}

#[tokio::test]
async fn uses_etags_and_survives_rate_limits() {
    let Some(test_db) = TestDb::create().await else {
        return;
    };
    let server = MockServer::start().await;
    mount_github(&server).await;
    let router = setup(&test_db, &server, None).await;
    let github = GithubClient::new(server.uri(), None).unwrap();

    sync::sync_once(&test_db.pool, &github, false)
        .await
        .unwrap();
    let report = sync::sync_once(&test_db.pool, &github, true).await.unwrap();
    assert_eq!(
        report.unchanged, 1,
        "a matching ETag yields 304 Not Modified"
    );

    // GitHub starts rate limiting: cached data must remain available.
    server.reset().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(403)
                .insert_header("x-ratelimit-remaining", "0")
                .insert_header("x-ratelimit-reset", "4102444800"),
        )
        .mount(&server)
        .await;
    let report = sync::sync_once(&test_db.pool, &github, true).await.unwrap();
    assert!(report.rate_limited_until.is_some());
    let (_, body) = get(&router, "/api/v1/releases").await;
    assert_eq!(body["pagination"]["total"], 3);

    // Server errors are recorded and also keep the cache.
    server.reset().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(502))
        .mount(&server)
        .await;
    let report = sync::sync_once(&test_db.pool, &github, false)
        .await
        .unwrap();
    assert_eq!(report.failed, 2);
    let (_, body) = get(&router, "/api/v1/releases").await;
    assert_eq!(body["pagination"]["total"], 3);

    // A repository that disappears has its releases removed.
    server.reset().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    sync::sync_once(&test_db.pool, &github, false)
        .await
        .unwrap();
    let (_, body) = get(&router, "/api/v1/releases").await;
    assert_eq!(body["pagination"]["total"], 0);

    test_db.drop().await;
}

#[tokio::test]
async fn protects_admin_endpoints() {
    let Some(test_db) = TestDb::create().await else {
        return;
    };
    let server = MockServer::start().await;

    let disabled = setup(&test_db, &server, None).await;
    let response = disabled
        .oneshot(
            Request::post("/api/v1/admin/sync")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let token = "t".repeat(40);
    let router = setup(&test_db, &server, Some(&token)).await;
    let response = router
        .clone()
        .oneshot(
            Request::post("/api/v1/admin/sync")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let response = router
        .clone()
        .oneshot(
            Request::post("/api/v1/admin/sync")
                .header(header::AUTHORIZATION, "Bearer wrong")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let response = router
        .oneshot(
            Request::post("/api/v1/admin/sync")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::ACCEPTED);

    test_db.drop().await;
}

#[tokio::test]
async fn sets_security_and_cors_headers() {
    let Some(test_db) = TestDb::create().await else {
        return;
    };
    let server = MockServer::start().await;
    let router = setup(&test_db, &server, None).await;

    let response = router
        .clone()
        .oneshot(
            Request::get("/api/v1/apps")
                .header(header::ORIGIN, "https://softfern.sumox.net")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let headers = response.headers();
    assert_eq!(headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    assert_eq!(
        headers[header::ACCESS_CONTROL_ALLOW_ORIGIN],
        "https://softfern.sumox.net"
    );
    assert!(
        headers[header::CACHE_CONTROL]
            .to_str()
            .unwrap()
            .starts_with("public")
    );
    assert!(headers.contains_key("x-request-id"));

    let response = router
        .oneshot(
            Request::get("/api/v1/apps")
                .header(header::ORIGIN, "https://evil.example")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(
        !response
            .headers()
            .contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN)
    );

    test_db.drop().await;
}

#[tokio::test]
async fn catalog_sync_removes_dropped_applications() {
    let Some(test_db) = TestDb::create().await else {
        return;
    };
    let catalog = Catalog::parse(CATALOG, "Softfern").unwrap();
    db::apps::sync_catalog(&test_db.pool, &catalog, "Softfern")
        .await
        .unwrap();
    let mut smaller = catalog.clone();
    smaller.apps.truncate(1);
    db::apps::sync_catalog(&test_db.pool, &smaller, "Softfern")
        .await
        .unwrap();
    let apps = db::apps::list(&test_db.pool).await.unwrap();
    assert_eq!(apps.len(), 1);
    assert_eq!(apps[0].slug, "softfern-notes");
    test_db.drop().await;
}
