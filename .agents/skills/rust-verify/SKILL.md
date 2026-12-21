---
name: Rust Verify
description: Rust 클라이언트·서버 변경 후 포맷, 클리피, 테스트와 스크립트·워크플로 문법 검사를 실행하고 실패 원인을 정리할 때 사용합니다.
---

# Rust Verify

이 저장소의 변경을 커밋하거나 PR에 올리기 전에 실행하는 검증 절차입니다. 결과는 추측하지 않고 실행 출력으로 확인합니다.

## 게이트

| 순서 | 명령 | 대상 |
| --- | --- | --- |
| 1 | `cargo fmt --all -- --check` | 전체 워크스페이스 포맷 |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | 클라이언트·서버 경고 |
| 3 | `cargo test --workspace` | 클라이언트·서버 테스트 |
| 4 | `bash -n scripts/*.sh` | 셸 스크립트 문법 |
| 5 | YAML 파싱 | `.github/workflows/*.yml` |

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
bash -n scripts/*.sh
ruby -ryaml -e 'ARGV.each { |f| YAML.load_file(f); puts "ok #{f}" }' .github/workflows/*.yml
```

문서만 바꾼 경우에도 1~5를 모두 실행합니다. Rust 코드가 없으면 1~3은 캐시로 빠르게 끝납니다.

## 추가 검증

변경 범위에 따라 아래를 더 실행합니다.

```bash
# 클라이언트만 빠르게
cargo test -p gpui-test

# .env 파서
cargo test -p gpui-test --test dotenv_parsing

# 서버만
cargo test -p tetris-server

# 특정 테스트
cargo test -p gpui-test <필터>

# 문서 상대 링크 점검 (저장소 루트 기준)
# 깨진 상대 링크가 없는지 스크립트로 확인
```

환경변수 설정 코드를 건드렸다면 아래 세 경우를 모두 확인합니다.

```bash
cargo test -p gpui-test
TETRIS_API_URL=https://gpui-test-soft-snowflake-7095.fly.dev cargo test -p gpui-test
TETRIS_API_URL= cargo test -p gpui-test
```

빌드 주입을 확인할 때는 빌드 결과에서 문자열을 확인합니다.

```bash
cargo build -p gpui-test
strings target/debug/gpui-test | rg gpui-test-soft-snowflake
```

## 실패 처리

- 실패하면 명령과 출력 마지막 부분을 그대로 기록합니다.
- `clippy` 경고는 예외를 허용하지 말고 코드를 고치거나 이유를 PR에 적습니다.
- 테스트가 실제로 문제를 잡는지 확인하려면 코드를 일부러 망가뜨리거나 환경변수를 잘못 넣어 실패하는지 봅니다.
- 실패한 검증을 "통과함"으로 보고하지 않습니다. 실행할 수 없으면 이유와 대체 확인 방법을 적습니다.

## 보고 형식

```text
- cargo fmt: 통과
- cargo clippy: 통과
- cargo test --workspace: client 28 + 7, server 7 통과
- bash -n / workflow YAML: 통과
```
