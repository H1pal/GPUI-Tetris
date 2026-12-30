# 테스트

테스트 구조, 실행 명령, 새 테스트를 추가하는 기준과 수동 QA 체크리스트입니다.

## 자동 테스트 구조

| 범위 | 위치 | 대상 |
| --- | --- | --- |
| 클라이언트 단위 테스트 | `src/*.rs`의 `#[cfg(test)] mod tests` | 게임 규칙, 세션/리플레이, 설정, 저장소, API URL 처리, 업데이트 확인(버전 비교·릴리스 파싱·건너뛰기) |
| 클라이언트 통합 테스트 | `tests/dotenv_parsing.rs` | `build_support/dotenv.rs`의 `.env` 파서·우선순위 |
| 서버 단위 테스트 | `server/src/*.rs`의 `#[cfg(test)] mod tests` | 라우트 검증, DB 쿼리, 점수 제출 규칙 |

## 실행 명령

```bash
# 전체
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# 클라이언트만
cargo test -p gpui-test
cargo test -p gpui-test --test dotenv_parsing

# 서버만
cargo test -p tetris-server

# 특정 테스트
cargo test -p gpui-test settings::tests::server_label_hints_when_url_is_missing
```

서버는 네트워크 소켓 없이 단위 테스트로 검증합니다. 클라이언트 단위 테스트도 실제 서버에 요청을 보내지 않습니다.

## 테스트 작성 규칙

- 버그 수정은 **실패하는 테스트를 먼저 추가**하고, 수정 후 통과하는지 확인합니다.
- 새 동작은 정상 경로와 경계값·빈 값·오류 경로를 함께 검증합니다.
- 네트워크·시간·난수에 의존하지 않도록 seed, 고정 시각, 임시 디렉터리를 사용합니다.
- 임시 파일은 테스트 종료 시 정리합니다.
- 환경변수에 의존하는 테스트는 실행 환경을 바꾸지 말고, 주입할 값을 인자로 받는 함수로 분리해 테스트합니다.
  예: `Settings::override_server_url`, `Storage::load_settings_without_env`, `dotenv::resolve`
- 테스트가 통과하는지만 보지 말고, 코드를 일부러 망가뜨렸을 때 테스트가 실패하는지도 확인합니다.

## CI 게이트

| 워크플로 | 조건 | 검사 |
| --- | --- | --- |
| `.github/workflows/ci.yml` (`server`) | `develop`·`main` PR 및 push | `cargo fmt`, `clippy -p tetris-server`, `test -p tetris-server` |
| `.github/workflows/ci.yml` (`client`) | `develop`·`main` PR 및 push | `cargo test -p gpui-test`, `clippy -p gpui-test` |
| `.github/workflows/release-macos.yml` | `v*` 태그, 수동 실행 | 서버 URL 확인, 테스트, 앱 번들 빌드 |

PR을 올린 뒤 `gh pr checks <번호> --watch`로 CI 결과를 확인합니다. 실패하면 로그를 읽고 원인을 수정한 뒤 다시 실행합니다.

## 수동 QA 체크리스트

자동 테스트로 확인하기 어려운 UI·앱 번들 동작은 PR 본문에 결과를 적습니다.

| 시나리오 | 확인 내용 |
| --- | --- |
| 앱 실행 | 창이 열리고 메뉴 화면이 표시됨 |
| 기본 게임 | Enter로 시작, 이동·회전·홀드·하드 드롭·일시정지 동작 |
| 게임 종료 | 점수와 기록이 저장되고 결과 화면이 표시됨 |
| 리플레이 종료 | 하드 드롭으로 끝낸 게임의 리플레이를 끝까지 재생해 최종 보드와 점수가 실제 플레이와 일치하는지 확인 |
| 점수 업로드 | 서버가 켜져 있을 때 업로드 성공, 실패 시 오류 메시지 표시 |
| 순위표 | 상위 기록과 내 순위가 표시됨 |
| 서버 URL 미설정 | 서버 URL이 빈 빌드에서 `not configured` 표시, 요청 시 안내 메시지 |
| 설정 | 닉네임·서버 URL·키 바인딩 변경과 저장, Reset Defaults 동작 |
| 업데이트 알림 | 최신 릴리스가 현재 버전보다 높을 때 메뉴 배너 표시, `Open Releases`·`Skip This Version` 동작, 설정 `Updates` 행 수동 확인·상태 표시 |
| 데이터 격리 | `TETRIS_DATA_DIR`을 지정하면 별도 설정·기록 사용 |
| 앱 번들 | `dist/Tetris.app` 실행, Dock/메뉴 종료 동작 |
| 서명 | `codesign --verify --strict --verbose=2 dist/Tetris.app` 통과 |
| curl 설치 | `install.sh --version <버전> --dir <임시경로>`로 설치·재설치, 번들 버전·서명 확인 |
| Homebrew cask | `brew fetch --cask gpui-tetris` 체크섬 확인, `brew install --cask gpui-tetris` 설치·caveats 표시 |

## 관련 문서

- [개발 환경](development.md)
- [설치](installation.md)
- [설정과 환경변수](configuration.md)
- [릴리스](release.md)
- [GitHub 작업 규칙](git-workflow.md)
