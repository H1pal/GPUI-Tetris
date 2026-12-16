#[cfg(test)]
use rusqlite::OptionalExtension;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Deserialize)]
pub struct SubmitRunRequest {
    pub run_id: String,
    pub player_id: String,
    #[serde(default)]
    pub nickname: Option<String>,
    pub score: u64,
    pub lines: u64,
    pub level: u64,
    pub duration_ms: u64,
    #[serde(default)]
    pub total_ticks: u64,
    pub started_at_ms: u64,
    pub ended_at_ms: u64,
    pub seed: u64,
    #[serde(default)]
    pub settings: Value,
    #[serde(default)]
    pub replay_events: Vec<Value>,
}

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BestRow {
    pub player_id: String,
    pub nickname: String,
    pub score: u64,
    pub lines: u64,
    pub level: u64,
    pub created_at_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BestIpRow {
    pub ip_hash: String,
    pub player_id: String,
    pub nickname: String,
    pub score: u64,
    pub lines: u64,
    pub level: u64,
    pub created_at_ms: u64,
}

pub fn init_schema(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA foreign_keys = ON;

        CREATE TABLE IF NOT EXISTS players (
            id TEXT PRIMARY KEY,
            nickname TEXT NOT NULL,
            created_at_ms INTEGER NOT NULL,
            updated_at_ms INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS runs (
            id TEXT PRIMARY KEY,
            player_id TEXT NOT NULL REFERENCES players(id),
            nickname TEXT NOT NULL,
            score INTEGER NOT NULL,
            lines INTEGER NOT NULL,
            level INTEGER NOT NULL,
            duration_ms INTEGER NOT NULL,
            total_ticks INTEGER NOT NULL,
            seed TEXT NOT NULL,
            started_at_ms INTEGER NOT NULL,
            ended_at_ms INTEGER NOT NULL,
            settings_json TEXT NOT NULL,
            replay_json TEXT NOT NULL,
            ip_hash TEXT NOT NULL,
            created_at_ms INTEGER NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_runs_player_score
            ON runs(player_id, score DESC, created_at_ms ASC);
        CREATE INDEX IF NOT EXISTS idx_runs_ip_score
            ON runs(ip_hash, score DESC, created_at_ms ASC);
        ",
    )
}

pub fn normalize_nickname(nickname: Option<&str>, player_id: &str) -> String {
    let trimmed = nickname.unwrap_or("").trim();
    let truncated: String = trimmed.chars().take(20).collect();
    if truncated.is_empty() {
        format!("Player-{}", player_id.chars().take(6).collect::<String>())
    } else {
        truncated
    }
}

pub fn validate_run(run: &SubmitRunRequest) -> Result<(), String> {
    if run.run_id.trim().is_empty() || run.run_id.len() > 128 {
        return Err("run_id must be 1..=128 characters".to_string());
    }
    if run.player_id.trim().is_empty() || run.player_id.len() > 64 {
        return Err("player_id must be 1..=64 characters".to_string());
    }
    if run.score > 1_000_000_000 {
        return Err("score is out of range".to_string());
    }
    if run.lines > 1_000_000 {
        return Err("lines is out of range".to_string());
    }
    if run.level == 0 || run.level > 10_000 {
        return Err("level is out of range".to_string());
    }
    if run.duration_ms > 7 * 24 * 60 * 60 * 1000 {
        return Err("duration_ms is out of range".to_string());
    }
    if run.replay_events.len() > 200_000 {
        return Err("replay_events is too large".to_string());
    }
    if run.ended_at_ms > i64::MAX as u64
        || run.started_at_ms > i64::MAX as u64
        || run.score > i64::MAX as u64
        || run.lines > i64::MAX as u64
        || run.level > i64::MAX as u64
        || run.duration_ms > i64::MAX as u64
        || run.total_ticks > i64::MAX as u64
    {
        return Err("numeric field is out of range".to_string());
    }
    Ok(())
}

pub fn insert_run(
    conn: &Connection,
    run: &SubmitRunRequest,
    ip_hash: &str,
    created_at_ms: u64,
) -> Result<bool, String> {
    let nickname = normalize_nickname(run.nickname.as_deref(), &run.player_id);
    let created_at = created_at_ms as i64;

    conn.execute(
        "INSERT INTO players (id, nickname, created_at_ms, updated_at_ms)
         VALUES (?1, ?2, ?3, ?3)
         ON CONFLICT(id) DO UPDATE SET
             nickname = excluded.nickname,
             updated_at_ms = excluded.updated_at_ms",
        params![run.player_id, nickname, created_at],
    )
    .map_err(|error| format!("upsert player: {error}"))?;

    let settings_json = serde_json::to_string(&run.settings)
        .map_err(|error| format!("serialize settings: {error}"))?;
    let replay_json = serde_json::to_string(&run.replay_events)
        .map_err(|error| format!("serialize replay: {error}"))?;

    let inserted = conn
        .execute(
            "INSERT OR IGNORE INTO runs (
                id, player_id, nickname, score, lines, level, duration_ms,
                total_ticks, seed, started_at_ms, ended_at_ms,
                settings_json, replay_json, ip_hash, created_at_ms
             ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7,
                ?8, ?9, ?10, ?11,
                ?12, ?13, ?14, ?15
             )",
            params![
                run.run_id,
                run.player_id,
                nickname,
                run.score as i64,
                run.lines as i64,
                run.level as i64,
                run.duration_ms as i64,
                run.total_ticks as i64,
                run.seed.to_string(),
                run.started_at_ms as i64,
                run.ended_at_ms as i64,
                settings_json,
                replay_json,
                ip_hash,
                created_at,
            ],
        )
        .map_err(|error| format!("insert run: {error}"))?;

    Ok(inserted > 0)
}

pub fn best_runs_per_player(conn: &Connection) -> Result<Vec<BestRow>, String> {
    let mut statement = conn
        .prepare(
            "WITH ranked AS (
                SELECT
                    r.player_id,
                    p.nickname,
                    r.score,
                    r.lines,
                    r.level,
                    r.created_at_ms,
                    ROW_NUMBER() OVER (
                        PARTITION BY r.player_id
                        ORDER BY r.score DESC, r.created_at_ms ASC, r.id ASC
                    ) AS rn
                FROM runs r
                JOIN players p ON p.id = r.player_id
             )
             SELECT player_id, nickname, score, lines, level, created_at_ms
             FROM ranked
             WHERE rn = 1
             ORDER BY score DESC, created_at_ms ASC, player_id ASC",
        )
        .map_err(|error| format!("prepare player leaderboard: {error}"))?;

    let rows = statement
        .query_map([], |row| {
            Ok(BestRow {
                player_id: row.get(0)?,
                nickname: row.get(1)?,
                score: row.get::<_, i64>(2)? as u64,
                lines: row.get::<_, i64>(3)? as u64,
                level: row.get::<_, i64>(4)? as u64,
                created_at_ms: row.get::<_, i64>(5)? as u64,
            })
        })
        .map_err(|error| format!("query player leaderboard: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("read player leaderboard: {error}"))?;

    Ok(rows)
}

pub fn best_runs_per_ip(conn: &Connection) -> Result<Vec<BestIpRow>, String> {
    let mut statement = conn
        .prepare(
            "WITH ranked AS (
                SELECT
                    r.ip_hash,
                    r.player_id,
                    p.nickname,
                    r.score,
                    r.lines,
                    r.level,
                    r.created_at_ms,
                    ROW_NUMBER() OVER (
                        PARTITION BY r.ip_hash
                        ORDER BY r.score DESC, r.created_at_ms ASC, r.id ASC
                    ) AS rn
                FROM runs r
                JOIN players p ON p.id = r.player_id
             )
             SELECT ip_hash, player_id, nickname, score, lines, level, created_at_ms
             FROM ranked
             WHERE rn = 1
             ORDER BY score DESC, created_at_ms ASC, ip_hash ASC",
        )
        .map_err(|error| format!("prepare ip leaderboard: {error}"))?;

    let rows = statement
        .query_map([], |row| {
            Ok(BestIpRow {
                ip_hash: row.get(0)?,
                player_id: row.get(1)?,
                nickname: row.get(2)?,
                score: row.get::<_, i64>(3)? as u64,
                lines: row.get::<_, i64>(4)? as u64,
                level: row.get::<_, i64>(5)? as u64,
                created_at_ms: row.get::<_, i64>(6)? as u64,
            })
        })
        .map_err(|error| format!("query ip leaderboard: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("read ip leaderboard: {error}"))?;

    Ok(rows)
}

pub fn leaderboard(
    conn: &Connection,
    player_id: Option<&str>,
    ip_hash: &str,
    limit: usize,
) -> Result<LeaderboardResponse, String> {
    let limit = limit.clamp(1, 100);
    let player_rows = best_runs_per_player(conn)?;
    let entries = player_rows
        .iter()
        .take(limit)
        .enumerate()
        .map(|(index, row)| LeaderboardEntry {
            rank: index as u64 + 1,
            player_id: row.player_id.clone(),
            nickname: row.nickname.clone(),
            best_score: row.score,
            lines: row.lines,
            level: row.level,
            achieved_at_ms: row.created_at_ms,
        })
        .collect();

    let player_rank = player_id.and_then(|wanted| {
        player_rows
            .iter()
            .enumerate()
            .find(|(_, row)| row.player_id == wanted)
            .map(|(index, row)| RankInfo {
                rank: index as u64 + 1,
                best_score: row.score,
                player_id: Some(row.player_id.clone()),
                nickname: Some(row.nickname.clone()),
            })
    });

    let ip_rows = best_runs_per_ip(conn)?;
    let ip_rank = ip_rows
        .iter()
        .enumerate()
        .find(|(_, row)| row.ip_hash == ip_hash)
        .map(|(index, row)| RankInfo {
            rank: index as u64 + 1,
            best_score: row.score,
            player_id: Some(row.player_id.clone()),
            nickname: Some(row.nickname.clone()),
        });

    Ok(LeaderboardResponse {
        entries,
        player_rank,
        ip_rank,
    })
}

/// Returns the best score for a player, used by lightweight client checks/tests.
#[cfg(test)]
pub fn player_best(conn: &Connection, player_id: &str) -> Result<Option<u64>, String> {
    conn.query_row(
        "SELECT MAX(score) FROM runs WHERE player_id = ?1",
        params![player_id],
        |row| row.get::<_, Option<i64>>(0),
    )
    .optional()
    .map_err(|error| format!("query player best: {error}"))
    .map(|value| value.flatten().map(|score| score as u64))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn memory_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        init_schema(&conn).unwrap();
        conn
    }

    fn sample(run_id: &str, player_id: &str, nickname: &str, score: u64) -> SubmitRunRequest {
        SubmitRunRequest {
            run_id: run_id.to_string(),
            player_id: player_id.to_string(),
            nickname: Some(nickname.to_string()),
            score,
            lines: score / 100,
            level: 1,
            duration_ms: 5_000,
            total_ticks: 300,
            started_at_ms: 1_000,
            ended_at_ms: 6_000,
            seed: 42,
            settings: json!({"preview_count": 3, "starting_level": 1}),
            replay_events: vec![json!({"tick": 10, "action": "hard_drop"})],
        }
    }

    #[test]
    fn validation_rejects_invalid_fields() {
        let mut run = sample("r1", "p1", "Neo", 100);
        assert!(validate_run(&run).is_ok());
        run.score = u64::MAX;
        assert!(validate_run(&run).is_err());
        let run = sample("", "p1", "Neo", 100);
        assert!(validate_run(&run).is_err());
    }

    #[test]
    fn leaderboard_keeps_best_run_per_player_and_tiebreaks_by_time() {
        let conn = memory_db();
        assert!(insert_run(&conn, &sample("r1", "p1", "Alice", 1000), "ip-a", 100).unwrap());
        assert!(insert_run(&conn, &sample("r2", "p1", "Alice", 2500), "ip-a", 200).unwrap());
        assert!(insert_run(&conn, &sample("r3", "p2", "Bob", 2500), "ip-b", 150).unwrap());
        assert!(insert_run(&conn, &sample("r4", "p3", "Carol", 1800), "ip-c", 300).unwrap());

        let board = leaderboard(&conn, Some("p1"), "ip-a", 10).unwrap();
        assert_eq!(board.entries.len(), 3);
        assert_eq!(board.entries[0].nickname, "Bob");
        assert_eq!(board.entries[0].best_score, 2500);
        assert_eq!(board.entries[1].nickname, "Alice");
        assert_eq!(board.entries[1].best_score, 2500);
        assert_eq!(board.entries[1].rank, 2);
        assert_eq!(board.player_rank.unwrap().rank, 2);
        assert_eq!(board.ip_rank.unwrap().rank, 2);
        assert_eq!(player_best(&conn, "p1").unwrap(), Some(2500));
    }

    #[test]
    fn duplicate_run_id_is_idempotent() {
        let conn = memory_db();
        let run = sample("same-id", "p1", "Alice", 1000);
        assert!(insert_run(&conn, &run, "ip-a", 100).unwrap());
        assert!(!insert_run(&conn, &run, "ip-a", 200).unwrap());
        let best = player_best(&conn, "p1").unwrap();
        assert_eq!(best, Some(1000));
    }

    #[test]
    fn ip_rank_uses_best_score_for_same_ip_across_players() {
        let conn = memory_db();
        insert_run(&conn, &sample("r1", "p1", "Alice", 1000), "ip-a", 100).unwrap();
        insert_run(&conn, &sample("r2", "p2", "Bob", 900), "ip-b", 110).unwrap();
        insert_run(&conn, &sample("r3", "p3", "Carol", 2000), "ip-a", 120).unwrap();

        let board = leaderboard(&conn, Some("p1"), "ip-a", 10).unwrap();
        assert_eq!(board.player_rank.as_ref().unwrap().rank, 2);
        assert_eq!(board.ip_rank.as_ref().unwrap().rank, 1);
        assert_eq!(board.ip_rank.as_ref().unwrap().best_score, 2000);

        let board_b = leaderboard(&conn, Some("p2"), "ip-b", 10).unwrap();
        assert_eq!(board_b.ip_rank.as_ref().unwrap().rank, 2);
    }

    #[test]
    fn limit_is_applied_but_my_rank_still_resolves() {
        let conn = memory_db();
        for index in 0..5 {
            let player = format!("p{index}");
            insert_run(
                &conn,
                &sample(
                    &format!("r{index}"),
                    &player,
                    &format!("P{index}"),
                    (index + 1) * 100,
                ),
                "ip",
                100 + index,
            )
            .unwrap();
        }
        let board = leaderboard(&conn, Some("p0"), "ip", 2).unwrap();
        assert_eq!(board.entries.len(), 2);
        assert_eq!(board.player_rank.unwrap().rank, 5);
    }
}
