//! Unit tests for the `.env` reader used by `build.rs`.

#[path = "../build_support/dotenv.rs"]
mod dotenv;

#[test]
fn parses_plain_quoted_and_export_values() {
    let plain = dotenv::lookup("TETRIS_API_URL=https://example.com/\n", "TETRIS_API_URL");
    assert_eq!(plain.as_deref(), Some("https://example.com"));

    let quoted = dotenv::lookup(
        "TETRIS_API_URL=\"https://example.com/\"\n",
        "TETRIS_API_URL",
    );
    assert_eq!(quoted.as_deref(), Some("https://example.com"));

    let single = dotenv::lookup("TETRIS_API_URL='https://example.com'\n", "TETRIS_API_URL");
    assert_eq!(single.as_deref(), Some("https://example.com"));

    let exported = dotenv::lookup(
        "export TETRIS_API_URL=https://example.com\n",
        "TETRIS_API_URL",
    );
    assert_eq!(exported.as_deref(), Some("https://example.com"));

    let spaced = dotenv::lookup("TETRIS_API_URL = https://example.com \n", "TETRIS_API_URL");
    assert_eq!(spaced.as_deref(), Some("https://example.com"));
}

#[test]
fn ignores_comments_blank_lines_and_other_keys() {
    let contents = "\
# TETRIS_API_URL=https://commented.example

OTHER=https://other.example
TETRIS_API_URL=https://example.com # trailing note
";
    assert_eq!(
        dotenv::lookup(contents, "TETRIS_API_URL").as_deref(),
        Some("https://example.com")
    );

    let quoted_with_comment = dotenv::lookup(
        "TETRIS_API_URL=\"https://example.com\" # note\n",
        "TETRIS_API_URL",
    );
    assert_eq!(quoted_with_comment.as_deref(), Some("https://example.com"));
}

#[test]
fn strips_inline_comments_only_after_whitespace() {
    let tab_comment = dotenv::lookup(
        "TETRIS_API_URL=https://example.com\t# note\n",
        "TETRIS_API_URL",
    );
    assert_eq!(tab_comment.as_deref(), Some("https://example.com"));

    let fragment = dotenv::lookup(
        "TETRIS_API_URL=https://example.com/#section\n",
        "TETRIS_API_URL",
    );
    assert_eq!(fragment.as_deref(), Some("https://example.com/#section"));
}

#[test]
fn last_definition_wins_and_blank_values_clear_earlier_ones() {
    let contents = "\
TETRIS_API_URL=https://first.example
TETRIS_API_URL=https://second.example
";
    assert_eq!(
        dotenv::lookup(contents, "TETRIS_API_URL").as_deref(),
        Some("https://second.example")
    );

    let cleared = "\
TETRIS_API_URL=https://first.example
TETRIS_API_URL=
";
    assert_eq!(dotenv::lookup(cleared, "TETRIS_API_URL"), None);
}

#[test]
fn process_env_wins_even_when_blank() {
    let env_file = Some("TETRIS_API_URL=https://file.example\n");

    assert_eq!(
        dotenv::resolve(Some("https://env.example/"), env_file, "TETRIS_API_URL").as_deref(),
        Some("https://env.example")
    );
    // An explicitly blank variable suppresses the `.env` fallback.
    assert_eq!(
        dotenv::resolve(Some("  "), env_file, "TETRIS_API_URL"),
        None
    );
    // Only a missing variable falls back to `.env`.
    assert_eq!(
        dotenv::resolve(None, env_file, "TETRIS_API_URL").as_deref(),
        Some("https://file.example")
    );
    assert_eq!(dotenv::resolve(None, None, "TETRIS_API_URL"), None);
}

#[test]
fn handles_crlf_and_missing_key() {
    let crlf = "TETRIS_API_URL=https://example.com/\r\n";
    assert_eq!(
        dotenv::lookup(crlf, "TETRIS_API_URL").as_deref(),
        Some("https://example.com")
    );
    assert_eq!(dotenv::lookup("OTHER=1\n", "TETRIS_API_URL"), None);
}

#[test]
fn normalize_rejects_blank_and_strips_slashes() {
    assert_eq!(dotenv::normalize("  "), None);
    assert_eq!(dotenv::normalize(" / "), None);
    assert_eq!(
        dotenv::normalize(" http://127.0.0.1:8080/// ").as_deref(),
        Some("http://127.0.0.1:8080")
    );
}
