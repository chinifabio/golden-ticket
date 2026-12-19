use axum::{
    extract::{Path, Request, State},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{delete, get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};

use crate::auth;
use crate::config::Config;
use crate::db::{ContactWithTicket, Db, DbError, TicketSummary};
use crate::origin::{self, ResolvedOrigin};

const ADMIN_HTML: &str = include_str!("templates/admin.html");
const TICKET_HTML: &str = include_str!("templates/ticket.html");

const NOT_FOUND_HTML: &str = r#"<!DOCTYPE html>
<html lang="it">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>Ticket non trovato</title>
  <style>
    body { margin: 0; min-height: 100vh; display: grid; place-items: center; background: #0f172a; color: #e2e8f0; font-family: system-ui, sans-serif; text-align: center; padding: 1.5rem; }
    h1 { margin: 0 0 0.5rem; font-size: 1.5rem; }
    p { margin: 0; color: #94a3b8; }
  </style>
</head>
<body>
  <div>
    <h1>Ticket non trovato</h1>
    <p>Questo link potrebbe non essere valido o essere stato sostituito da una nuova estrazione.</p>
  </div>
</body>
</html>"#;

#[derive(Clone)]
pub struct AppState {
    pub db: Db,
    pub config: Config,
}

#[derive(Serialize)]
struct AdminStateResponse {
    contacts: Vec<ContactWithTicket>,
    summary: TicketSummary,
    public_origin: Option<String>,
    protocol: &'static str,
    is_https: bool,
}

#[derive(Deserialize)]
struct AddContactsRequest {
    contacts: Vec<ContactInput>,
}

#[derive(Deserialize)]
struct ContactInput {
    name: String,
    phone: String,
}

#[derive(Serialize)]
struct GenerateResponse {
    generated_count: usize,
}

#[derive(Serialize)]
struct OkResponse {
    ok: bool,
}

#[derive(Serialize)]
struct ScrapedResponse {
    scraped: bool,
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
}

pub fn router(state: AppState) -> Router {
    let admin_routes = Router::new()
        .route("/admin", get(admin_page))
        .route("/api/admin/state", get(get_admin_state))
        .route("/api/contacts", post(add_contacts))
        .route("/api/contacts/{id}", delete(delete_contact))
        .route("/api/tickets/generate", post(generate_tickets))
        .route("/api/tickets/{id}/sent", post(mark_ticket_sent))
        .route("/api/admin/winner", get(get_winner))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            check_admin_origin,
        ))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            auth::require_admin_auth,
        ));

    Router::new()
        .route("/", get(root_redirect))
        .route("/health", get(health_check))
        .route("/ticket/{id}", get(get_ticket_page).post(scrape_ticket))
        .merge(admin_routes)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            security_headers,
        ))
        .with_state(state)
}

async fn security_headers(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let is_https = origin::resolve_public_origin(req.headers(), &state.config)
        .is_some_and(|o| o.is_https());
    let mut resp = next.run(req).await;
    let headers = resp.headers_mut();
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    if is_https {
        headers.insert(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=86400"),
        );
    }
    resp
}

async fn check_admin_origin(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let is_safe = matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS);
    if !is_safe {
        if let Some(origin_hdr) = req
            .headers()
            .get(header::ORIGIN)
            .and_then(|v| v.to_str().ok())
        {
            if !origin::is_allowed_origin(origin_hdr, req.headers(), &state.config) {
                return (StatusCode::FORBIDDEN, "Origine non consentita").into_response();
            }
        }
    }
    next.run(req).await
}

async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

fn no_store_html(status: StatusCode, body: String) -> Response {
    (
        status,
        [(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        )],
        Html(body),
    )
        .into_response()
}

fn db_err_response(err: DbError) -> Response {
    match err {
        DbError::NoContacts => (StatusCode::BAD_REQUEST, err.to_string()).into_response(),
        other => {
            eprintln!("internal error: {other}");
            (StatusCode::INTERNAL_SERVER_ERROR, "Errore interno del server").into_response()
        }
    }
}

async fn root_redirect() -> Redirect {
    Redirect::to("/admin")
}

async fn admin_page() -> Response {
    no_store_html(StatusCode::OK, ADMIN_HTML.to_string())
}

async fn get_admin_state(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let resolved = origin::resolve_public_origin(&headers, &state.config);
    match state.db.list_admin_state().await {
        Ok(admin_state) => Json(AdminStateResponse {
            contacts: admin_state.contacts,
            summary: admin_state.summary,
            public_origin: resolved.as_ref().map(ResolvedOrigin::as_origin),
            protocol: resolved.as_ref().map(|r| r.scheme).unwrap_or("http"),
            is_https: resolved.as_ref().is_some_and(ResolvedOrigin::is_https),
        })
        .into_response(),
        Err(err) => db_err_response(err),
    }
}

async fn add_contacts(
    State(state): State<AppState>,
    Json(payload): Json<AddContactsRequest>,
) -> Response {
    let items: Vec<(String, String)> = payload
        .contacts
        .into_iter()
        .map(|c| (c.name, c.phone))
        .collect();

    match state
        .db
        .add_contacts(items, state.config.default_country_code.as_deref())
        .await
    {
        Ok(result) => (StatusCode::OK, Json(result)).into_response(),
        Err(err) => db_err_response(err),
    }
}

async fn delete_contact(State(state): State<AppState>, Path(id): Path<i64>) -> Response {
    match state.db.delete_contact(id).await {
        Ok(true) => Json(OkResponse { ok: true }).into_response(),
        Ok(false) => (StatusCode::NOT_FOUND, "Contatto non trovato").into_response(),
        Err(err) => db_err_response(err),
    }
}

async fn generate_tickets(State(state): State<AppState>) -> Response {
    match state.db.generate_tickets().await {
        Ok(generated_count) => (StatusCode::OK, Json(GenerateResponse { generated_count }))
            .into_response(),
        Err(err) => db_err_response(err),
    }
}

async fn mark_ticket_sent(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    match state.db.mark_ticket_sent(&id).await {
        Ok(true) => Json(OkResponse { ok: true }).into_response(),
        Ok(false) => (StatusCode::NOT_FOUND, "Ticket non trovato").into_response(),
        Err(err) => db_err_response(err),
    }
}

async fn get_winner(State(state): State<AppState>) -> Response {
    match state.db.get_winner().await {
        Ok(Some(winner)) => Json(winner).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "Nessun ticket vincente presente").into_response(),
        Err(err) => db_err_response(err),
    }
}

async fn get_ticket_page(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    match state.db.get_ticket_public(&id).await {
        Ok(Some(ticket)) => {
            let (outcome_class, outcome_title, outcome_subtitle) = if ticket.is_winner {
                ("win", "HAI VINTO!", "Ticket vincente")
            } else {
                ("lose", "HAI PERSO", "Ritenta la prossima volta")
            };

            let is_scraped = ticket.scraped_at.is_some();
            let (scratch_canvas, hint_text) = if is_scraped {
                ("", "Già grattato!")
            } else {
                (
                    r#"<canvas id="scratch-canvas"></canvas>"#,
                    "Gratta il riquadro grigio per scoprire il tuo ticket.",
                )
            };

            let html = TICKET_HTML
                .replace("__OUTCOME_CLASS__", outcome_class)
                .replace("__OUTCOME_TITLE__", outcome_title)
                .replace("__OUTCOME_SUBTITLE__", outcome_subtitle)
                .replace("__SCRATCH_CANVAS__", scratch_canvas)
                .replace("__HINT_TEXT__", hint_text)
                .replace("__TICKET_ID__", &ticket.id)
                .replace("__IS_SCRAPED__", if is_scraped { "true" } else { "false" });

            no_store_html(StatusCode::OK, html)
        }
        Ok(None) => no_store_html(StatusCode::NOT_FOUND, NOT_FOUND_HTML.to_string()),
        Err(err) => db_err_response(err),
    }
}

async fn scrape_ticket(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    match state.db.mark_ticket_scraped(&id).await {
        Ok(true) => Json(ScrapedResponse { scraped: true }).into_response(),
        Ok(false) => (StatusCode::NOT_FOUND, "Ticket non trovato").into_response(),
        Err(err) => db_err_response(err),
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpStream};

    use tokio::net::TcpListener;

    use super::*;

    const AUTH_HEADER: &str = "Basic YWRtaW46c2VjcmV0"; // admin:secret

    struct HttpResp {
        status: u16,
        headers: String,
        body: String,
    }

    async fn spawn_test_server() -> SocketAddr {
        spawn_test_server_with_config(Config {
            admin_password: "secret".to_string(),
            database_path: ":memory:".to_string(),
            bind_addr: "127.0.0.1:0".to_string(),
            default_country_code: Some("39".to_string()),
            public_origin: Some("https://tickets.example.test".to_string()),
            trust_proxy_headers: false,
        })
        .await
    }

    async fn spawn_test_server_with_config(config: Config) -> SocketAddr {
        let db = Db::open(":memory:").await.expect("open in-memory db");
        let app = router(AppState { db, config });
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("local_addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        addr
    }

    async fn send_request(
        addr: SocketAddr,
        method: &str,
        path: &str,
        auth: Option<&str>,
        json_body: Option<&str>,
    ) -> HttpResp {
        send_request_with_headers(addr, method, path, auth, &[], json_body).await
    }

    async fn send_request_with_headers(
        addr: SocketAddr,
        method: &str,
        path: &str,
        auth: Option<&str>,
        extra_headers: &[(&str, &str)],
        json_body: Option<&str>,
    ) -> HttpResp {
        let path = path.to_string();
        let method = method.to_string();
        let auth = auth.map(str::to_string);
        let extra: Vec<(String, String)> = extra_headers
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        let body = json_body.map(str::to_string);

        tokio::task::spawn_blocking(move || {
            let mut stream = TcpStream::connect(addr).expect("connect");
            let body_bytes = body.as_deref().unwrap_or("");
            let mut req = format!(
                "{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n"
            );
            if let Some(a) = auth {
                req.push_str(&format!("Authorization: {a}\r\n"));
            }
            for (k, v) in extra {
                req.push_str(&format!("{k}: {v}\r\n"));
            }
            if body.is_some() {
                req.push_str("Content-Type: application/json\r\n");
                req.push_str(&format!("Content-Length: {}\r\n", body_bytes.len()));
            }
            req.push_str("\r\n");
            req.push_str(body_bytes);

            stream.write_all(req.as_bytes()).expect("write");
            let mut raw = String::new();
            stream.read_to_string(&mut raw).expect("read");

            let (head, resp_body) = raw.split_once("\r\n\r\n").expect("http response separator");
            let status_line = head.lines().next().expect("status line");
            let status: u16 = status_line
                .split_whitespace()
                .nth(1)
                .expect("status code")
                .parse()
                .expect("numeric status");

            HttpResp {
                status,
                headers: head.to_lowercase(),
                body: resp_body.to_string(),
            }
        })
        .await
        .expect("spawn_blocking join")
    }

    #[tokio::test(flavor = "current_thread")]
    async fn full_end_to_end_flow() {
        let addr = spawn_test_server().await;

        // 1. Auth required for admin page and APIs
        let unauth_admin = send_request(addr, "GET", "/admin", None, None).await;
        assert_eq!(unauth_admin.status, 401);
        assert!(unauth_admin.headers.contains("www-authenticate: basic"));

        let unauth_api = send_request(addr, "GET", "/api/admin/state", None, None).await;
        assert_eq!(unauth_api.status, 401);

        let authed_admin = send_request(addr, "GET", "/admin", Some(AUTH_HEADER), None).await;
        assert_eq!(authed_admin.status, 200);
        assert!(authed_admin.headers.contains("cache-control: no-store"));
        assert!(!authed_admin.body.to_lowercase().contains("golden ticket"));

        // 2. Generating with 0 contacts fails with 400
        let gen_empty =
            send_request(addr, "POST", "/api/tickets/generate", Some(AUTH_HEADER), None).await;
        assert_eq!(gen_empty.status, 400);

        // 3. Add contacts with normalization & deduplication
        let add_payload = r#"{"contacts":[
            {"name":"Alice","phone":"+39 333 111 2222"},
            {"name":"Alice Dup","phone":"00393331112222"},
            {"name":"Bob","phone":"392 444 5555"},
            {"name":"Carol","phone":"347 666 7777"}
        ]}"#;
        let add_resp = send_request(
            addr,
            "POST",
            "/api/contacts",
            Some(AUTH_HEADER),
            Some(add_payload),
        )
        .await;
        assert_eq!(add_resp.status, 200);
        let add_json: serde_json::Value = serde_json::from_str(&add_resp.body).unwrap();
        assert_eq!(add_json["added_count"], 3);
        assert_eq!(add_json["skipped_duplicates"], 1);
        assert_eq!(add_json["errors"].as_array().unwrap().len(), 0);

        // 4. Generate N tickets (exactly 1 winner, 22-char unique IDs)
        let gen_resp =
            send_request(addr, "POST", "/api/tickets/generate", Some(AUTH_HEADER), None).await;
        assert_eq!(gen_resp.status, 200);
        let gen_json: serde_json::Value = serde_json::from_str(&gen_resp.body).unwrap();
        assert_eq!(gen_json["generated_count"], 3);

        // 5. Admin state must NOT expose is_winner
        let state_resp =
            send_request(addr, "GET", "/api/admin/state", Some(AUTH_HEADER), None).await;
        assert_eq!(state_resp.status, 200);
        assert!(!state_resp.body.contains("is_winner"));
        let state_json: serde_json::Value = serde_json::from_str(&state_resp.body).unwrap();
        let contacts = state_json["contacts"].as_array().unwrap();
        assert_eq!(contacts.len(), 3);
        assert_eq!(contacts[1]["phone"], "393924445555");
        assert_eq!(state_json["public_origin"], "https://tickets.example.test");

        let first_ticket_ids: Vec<String> = contacts
            .iter()
            .map(|c| c["ticket_id"].as_str().unwrap().to_string())
            .collect();
        for tid in &first_ticket_ids {
            assert_eq!(tid.len(), 22);
        }

        // 6. Winner endpoint identifies winning ticket
        let winner_resp =
            send_request(addr, "GET", "/api/admin/winner", Some(AUTH_HEADER), None).await;
        assert_eq!(winner_resp.status, 200);
        let winner_json: serde_json::Value = serde_json::from_str(&winner_resp.body).unwrap();
        let winner_tid = winner_json["ticket_id"].as_str().unwrap().to_string();
        assert!(first_ticket_ids.contains(&winner_tid));

        // 7. Mark ticket sent (idempotent)
        let sent_path = format!("/api/tickets/{winner_tid}/sent");
        let sent1 = send_request(addr, "POST", &sent_path, Some(AUTH_HEADER), None).await;
        assert_eq!(sent1.status, 200);
        let sent2 = send_request(addr, "POST", &sent_path, Some(AUTH_HEADER), None).await;
        assert_eq!(sent2.status, 200);

        let state_after_sent =
            send_request(addr, "GET", "/api/admin/state", Some(AUTH_HEADER), None).await;
        let state_after_sent_json: serde_json::Value =
            serde_json::from_str(&state_after_sent.body).unwrap();
        assert_eq!(state_after_sent_json["summary"]["sent_count"], 1);

        // 8. Public GET /ticket/{id} preloads outcome + scratch canvas when unscraped
        let loser_tid = first_ticket_ids
            .iter()
            .find(|id| **id != winner_tid)
            .unwrap()
            .clone();

        let win_page = send_request(addr, "GET", &format!("/ticket/{winner_tid}"), None, None).await;
        assert_eq!(win_page.status, 200);
        assert!(win_page.headers.contains("cache-control: no-store"));
        assert!(win_page.body.contains("HAI VINTO!"));
        assert!(!win_page.body.to_lowercase().contains("golden ticket"));
        assert!(win_page.body.contains("const isScraped = false;"));
        assert!(win_page.body.contains("id=\"scratch-canvas\""));

        let lose_page = send_request(addr, "GET", &format!("/ticket/{loser_tid}"), None, None).await;
        assert_eq!(lose_page.status, 200);
        assert!(lose_page.body.contains("HAI PERSO"));
        assert!(!lose_page.body.to_lowercase().contains("golden ticket"));
        assert!(lose_page.body.contains("const isScraped = false;"));

        // 9. Public POST /ticket/{id} marks scraped idempotently; reload skips canvas
        let scrape1 = send_request(addr, "POST", &format!("/ticket/{winner_tid}"), None, None).await;
        assert_eq!(scrape1.status, 200);
        let scrape2 = send_request(addr, "POST", &format!("/ticket/{winner_tid}"), None, None).await;
        assert_eq!(scrape2.status, 200);

        let win_page_after =
            send_request(addr, "GET", &format!("/ticket/{winner_tid}"), None, None).await;
        assert_eq!(win_page_after.status, 200);
        assert!(win_page_after.body.contains("HAI VINTO!"));
        assert!(win_page_after.body.contains("const isScraped = true;"));
        assert!(!win_page_after.body.contains("<canvas id=\"scratch-canvas\">"));

        let state_after_scrape =
            send_request(addr, "GET", "/api/admin/state", Some(AUTH_HEADER), None).await;
        let state_after_scrape_json: serde_json::Value =
            serde_json::from_str(&state_after_scrape.body).unwrap();
        assert_eq!(state_after_scrape_json["summary"]["scraped_count"], 1);
        assert_eq!(state_after_scrape_json["summary"]["winner_scraped"], true);

        // 10. Unknown ticket returns 404
        let unknown_get = send_request(addr, "GET", "/ticket/does-not-exist", None, None).await;
        assert_eq!(unknown_get.status, 404);
        let unknown_post = send_request(addr, "POST", "/ticket/does-not-exist", None, None).await;
        assert_eq!(unknown_post.status, 404);

        // 11. Regenerating replaces tickets and invalidates old IDs
        let regen =
            send_request(addr, "POST", "/api/tickets/generate", Some(AUTH_HEADER), None).await;
        assert_eq!(regen.status, 200);
        let old_ticket =
            send_request(addr, "GET", &format!("/ticket/{winner_tid}"), None, None).await;
        assert_eq!(old_ticket.status, 404);

        // 12. Deleting a contact removes its ticket too
        let state_regen =
            send_request(addr, "GET", "/api/admin/state", Some(AUTH_HEADER), None).await;
        let state_regen_json: serde_json::Value =
            serde_json::from_str(&state_regen.body).unwrap();
        let victim_id = state_regen_json["contacts"][0]["id"].as_i64().unwrap();
        let victim_tid = state_regen_json["contacts"][0]["ticket_id"]
            .as_str()
            .unwrap()
            .to_string();

        let del = send_request(
            addr,
            "DELETE",
            &format!("/api/contacts/{victim_id}"),
            Some(AUTH_HEADER),
            None,
        )
        .await;
        assert_eq!(del.status, 200);

        let victim_ticket =
            send_request(addr, "GET", &format!("/ticket/{victim_tid}"), None, None).await;
        assert_eq!(victim_ticket.status, 404);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn health_proxy_origin_and_csrf_checks() {
        let addr = spawn_test_server_with_config(Config {
            admin_password: "secret".to_string(),
            database_path: ":memory:".to_string(),
            bind_addr: "127.0.0.1:0".to_string(),
            default_country_code: Some("39".to_string()),
            public_origin: None,
            trust_proxy_headers: true,
        })
        .await;

        // Public health check
        let health = send_request(addr, "GET", "/health", None, None).await;
        assert_eq!(health.status, 200);
        assert!(health.body.contains("\"ok\""));
        assert!(health.headers.contains("x-content-type-options: nosniff"));
        assert!(health.headers.contains("referrer-policy: no-referrer"));
        assert!(!health.headers.contains("strict-transport-security"));

        // Proxy headers resolve HTTPS origin + HSTS
        let state_https = send_request_with_headers(
            addr,
            "GET",
            "/api/admin/state",
            Some(AUTH_HEADER),
            &[
                ("X-Forwarded-Proto", "https"),
                ("X-Forwarded-Host", "ticket.tail.ts.net"),
            ],
            None,
        )
        .await;
        assert_eq!(state_https.status, 200);
        assert!(state_https.headers.contains("strict-transport-security: max-age=86400"));
        let state_json: serde_json::Value = serde_json::from_str(&state_https.body).unwrap();
        assert_eq!(state_json["public_origin"], "https://ticket.tail.ts.net");
        assert_eq!(state_json["protocol"], "https");
        assert_eq!(state_json["is_https"], true);

        // Cross-origin state-changing admin request rejected
        let evil = send_request_with_headers(
            addr,
            "POST",
            "/api/contacts",
            Some(AUTH_HEADER),
            &[("Origin", "https://evil.example")],
            Some(r#"{"contacts":[{"name":"Mallory","phone":"+393331112222"}]}"#),
        )
        .await;
        assert_eq!(evil.status, 403);

        // Matching forwarded origin accepted
        let good = send_request_with_headers(
            addr,
            "POST",
            "/api/contacts",
            Some(AUTH_HEADER),
            &[
                ("X-Forwarded-Proto", "https"),
                ("X-Forwarded-Host", "ticket.tail.ts.net"),
                ("Origin", "https://ticket.tail.ts.net"),
            ],
            Some(r#"{"contacts":[{"name":"Alice","phone":"+393331112222"}]}"#),
        )
        .await;
        assert_eq!(good.status, 200);
    }
}
