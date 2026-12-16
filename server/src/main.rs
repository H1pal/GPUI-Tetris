mod db;

use std::env;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::extract::{ConnectInfo, DefaultBodyLimit, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use db::{LeaderboardResponse, SubmitRunRequest};

#[derive(Clone)]
struct AppState {
    conn: Arc<Mutex<Connection>>,
    ip_salt: Arc<String>,
    trust_proxy: bool,
}

#[derive(Debug, Deserialize)]
struct LeaderboardParams {
    limit: Option<usize>,
    player_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: &'static str,
}

#[derive(Debug, Serialize)]
struct SubmitRunResponse {
    ok: bool,
    run_id: String,
    duplicate: bool,
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

fn hash_ip(ip: &str, salt: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(salt.as_bytes());
    hasher.update(b":");
    hasher.update(ip.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn client_ip(headers: &HeaderMap, addr: SocketAddr, trust_proxy: bool) -> String {
    if trust_proxy {
        // Fly.io's proxy overwrites Fly-Client-IP on every request, so a client cannot spoof it.
        // X-Forwarded-For is appended to (not replaced), so it is only a fallback for other proxies.
        if let Some(value) = headers
            .get("fly-client-ip")
            .and_then(|value| value.to_str().ok())
        {
            let value = value.trim();
            if !value.is_empty() {
                return value.to_string();
            }
        }
        if let Some(value) = headers
            .get("x-real-ip")
            .and_then(|value| value.to_str().ok())
        {
            let value = value.trim();
            if !value.is_empty() {
                return value.to_string();
            }
        }
        if let Some(value) = headers
            .get("x-forwarded-for")
            .and_then(|value| value.to_str().ok())
            && let Some(first) = value.split(',').next()
        {
            let first = first.trim();
            if !first.is_empty() {
                return first.to_string();
            }
        }
    }
    addr.ip().to_string()
}

fn error_response(
    status: StatusCode,
    message: impl Into<String>,
) -> (StatusCode, Json<ErrorResponse>) {
    (
        status,
        Json(ErrorResponse {
            error: message.into(),
        }),
    )
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

async fn get_leaderboard(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(params): Query<LeaderboardParams>,
) -> Result<Json<LeaderboardResponse>, (StatusCode, Json<ErrorResponse>)> {
    let ip = client_ip(&headers, addr, state.trust_proxy);
    let ip_hash = hash_ip(&ip, &state.ip_salt);
    let limit = params.limit.unwrap_or(50);

    let conn = state
        .conn
        .lock()
        .map_err(|_| error_response(StatusCode::INTERNAL_SERVER_ERROR, "database unavailable"))?;
    let response = db::leaderboard(&conn, params.player_id.as_deref(), &ip_hash, limit)
        .map_err(|error| error_response(StatusCode::INTERNAL_SERVER_ERROR, error))?;
    Ok(Json(response))
}

async fn post_run(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(payload): Json<SubmitRunRequest>,
) -> Result<(StatusCode, Json<SubmitRunResponse>), (StatusCode, Json<ErrorResponse>)> {
    if let Err(message) = db::validate_run(&payload) {
        return Err(error_response(StatusCode::BAD_REQUEST, message));
    }

    let ip = client_ip(&headers, addr, state.trust_proxy);
    let ip_hash = hash_ip(&ip, &state.ip_salt);
    let run_id = payload.run_id.clone();

    let conn = state
        .conn
        .lock()
        .map_err(|_| error_response(StatusCode::INTERNAL_SERVER_ERROR, "database unavailable"))?;
    match db::insert_run(&conn, &payload, &ip_hash, now_ms()) {
        Ok(inserted) => Ok((
            StatusCode::CREATED,
            Json(SubmitRunResponse {
                ok: true,
                run_id,
                duplicate: !inserted,
            }),
        )),
        Err(message) => Err(error_response(StatusCode::INTERNAL_SERVER_ERROR, message)),
    }
}

fn router(state: AppState) -> Router {
    Router::new()
        .route("/healthz", get(health))
        .route("/api/v1/leaderboard", get(get_leaderboard))
        .route("/api/v1/runs", post(post_run))
        .layer(DefaultBodyLimit::max(8 * 1024 * 1024))
        .with_state(state)
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}

#[tokio::main]
async fn main() {
    let bind: SocketAddr = env::var("TETRIS_BIND")
        .unwrap_or_else(|_| "0.0.0.0:8080".to_string())
        .parse()
        .expect("TETRIS_BIND must be a valid socket address, e.g. 0.0.0.0:8080");
    let db_path = env::var("TETRIS_DB").unwrap_or_else(|_| "tetris.db".to_string());
    let ip_salt =
        env::var("TETRIS_IP_SALT").unwrap_or_else(|_| "change-this-salt-in-production".to_string());
    let trust_proxy = env::var("TETRIS_TRUST_PROXY")
        .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    let conn = Connection::open(&db_path).expect("failed to open sqlite database");
    db::init_schema(&conn).expect("failed to initialize database schema");

    let state = AppState {
        conn: Arc::new(Mutex::new(conn)),
        ip_salt: Arc::new(ip_salt),
        trust_proxy,
    };
    let app = router(state);
    let listener = tokio::net::TcpListener::bind(bind)
        .await
        .expect("failed to bind server address");
    eprintln!("tetris-server listening on http://{bind} (db: {db_path})");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .expect("server error");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_ip_prefers_fly_header_and_ignores_spoofable_headers() {
        let addr: SocketAddr = "10.0.0.1:1234".parse().unwrap();
        let mut headers = HeaderMap::new();
        headers.insert("fly-client-ip", "203.0.113.7".parse().unwrap());
        headers.insert("x-forwarded-for", "1.2.3.4, 5.6.7.8".parse().unwrap());

        assert_eq!(client_ip(&headers, addr, true), "203.0.113.7");
        assert_eq!(client_ip(&headers, addr, false), "10.0.0.1");
    }

    #[test]
    fn hash_ip_is_stable_and_salted() {
        let a = hash_ip("127.0.0.1", "salt");
        let b = hash_ip("127.0.0.1", "salt");
        let c = hash_ip("127.0.0.1", "other-salt");
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_eq!(a.len(), 64);
    }
}
