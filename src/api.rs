use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::record::{GameRun, ReplayEvent};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LeaderboardEntry {
    pub rank: u64,
    pub player_id: String,
    pub nickname: String,
    pub best_score: u64,
    pub lines: u64,
    pub level: u64,
    pub achieved_at_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RankInfo {
    pub rank: u64,
    pub best_score: u64,
    pub player_id: Option<String>,
    pub nickname: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LeaderboardResponse {
    pub entries: Vec<LeaderboardEntry>,
    pub player_rank: Option<RankInfo>,
    pub ip_rank: Option<RankInfo>,
}

#[derive(Clone, Debug, Serialize)]
struct SubmitRunPayload<'a> {
    run_id: &'a str,
    player_id: &'a str,
    nickname: &'a str,
    score: u32,
    lines: u32,
    level: u32,
    duration_ms: u64,
    total_ticks: u64,
    started_at_ms: u64,
    ended_at_ms: u64,
    seed: u64,
    settings: RunSettingsPayload,
    replay_events: &'a [ReplayEvent],
}

#[derive(Clone, Copy, Debug, Serialize)]
struct RunSettingsPayload {
    preview_count: usize,
    starting_level: u32,
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        // Fly.io stops idle machines; a cold start can take a few seconds, so keep
        // these generous enough that the first request after a wake-up still succeeds.
        .timeout_connect(Duration::from_secs(5))
        .timeout_read(Duration::from_secs(10))
        .timeout_write(Duration::from_secs(10))
        .build()
}

fn require_server_url(server_url: &str) -> Result<&str, String> {
    let trimmed = server_url.trim();
    if trimmed.is_empty() {
        return Err(
            "server URL is not configured: set TETRIS_API_URL in .env or the environment"
                .to_string(),
        );
    }
    Ok(trimmed)
}

fn endpoint(server_url: &str, path: &str) -> String {
    format!("{}{}", server_url.trim_end_matches('/'), path)
}

pub fn submit_run(server_url: &str, run: &GameRun) -> Result<(), String> {
    let server_url = require_server_url(server_url)?;
    let payload = SubmitRunPayload {
        run_id: &run.id,
        player_id: &run.player_id,
        nickname: &run.nickname,
        score: run.score,
        lines: run.lines,
        level: run.level,
        duration_ms: run.duration_ms,
        total_ticks: run.total_ticks,
        started_at_ms: run.started_at_ms,
        ended_at_ms: run.ended_at_ms,
        seed: run.seed,
        settings: RunSettingsPayload {
            preview_count: run.settings.preview_count,
            starting_level: run.settings.starting_level,
        },
        replay_events: &run.replay_events,
    };

    agent()
        .post(&endpoint(server_url, "/api/v1/runs"))
        .send_json(&payload)
        .map(|_| ())
        .map_err(|error| format!("upload failed: {error}"))
}

pub fn fetch_leaderboard(
    server_url: &str,
    player_id: &str,
    limit: usize,
) -> Result<LeaderboardResponse, String> {
    let server_url = require_server_url(server_url)?;
    let response = agent()
        .get(&endpoint(server_url, "/api/v1/leaderboard"))
        .query("limit", &limit.to_string())
        .query("player_id", player_id)
        .call()
        .map_err(|error| format!("leaderboard failed: {error}"))?;

    response
        .into_json::<LeaderboardResponse>()
        .map_err(|error| format!("invalid leaderboard response: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoint_trims_trailing_slash() {
        assert_eq!(
            endpoint("http://localhost:8080/", "/api/v1/runs"),
            "http://localhost:8080/api/v1/runs"
        );
    }

    #[test]
    fn blank_server_url_is_rejected_before_any_request() {
        let error = require_server_url("   ").unwrap_err();
        assert!(error.contains("TETRIS_API_URL"));
        assert_eq!(
            require_server_url(" http://localhost:8080 ").unwrap(),
            "http://localhost:8080"
        );
    }
}
