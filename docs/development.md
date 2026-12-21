# 개발 환경

클라이언트(GPUI, macOS 전용)와 서버(Axum + SQLite)를 로컬에서 실행하고 디버깅하는 방법입니다.
설정값의 우선순위는 [설정과 환경변수](configuration.md)를 참고합니다.

## 요구 사항

| 도구 | 용도 |
| --- | --- |
| Rust stable (edition 2024) | 클라이언트·서버 빌드 |
| macOS | GPUI 클라이언트 실행·앱 번들 생성 |
| Docker / docker compose | 서버 컨테이너 로컬 실행 (선택) |
| Python 3 | `scripts/generate-icon.py` 아이콘 생성 (선택) |

## 저장소 구조

```text
src/                  GPUI 클라이언트 (게임, 세션, 설정, API, UI)
server/src/           Axum 서버 (라우트, SQLite)
build.rs              TETRIS_API_URL을 빌드 시 주입
build_support/        .env 파서 (build.rs와 테스트가 공유)
tests/                통합 테스트
scripts/              macOS 번들·아이콘 생성
docs/                 개발·운영 문서
.github/              CI, 릴리스, 이슈/PR 양식
```

## 최초 실행

```bash
cp .env.example .env   # TETRIS_API_URL을 배포 서버 주소로 수정
cargo run               # 클라이언트
```

`.env`는 git에 커밋되지 않습니다. 서버 URL은 소스 코드가 아니라 `.env` 또는 빌드 환경변수에서 컴파일 시 주입됩니다.
`.env`를 빌드한 뒤에 만들었다면 `touch build.rs`로 다시 읽게 하세요.

## 서버 실행

```bash
# 클라이언트와 같은 저장소에서
cargo run -p tetris-server

# 또는 컨테이너로
export TETRIS_IP_SALT="$(openssl rand -hex 32)"
docker compose up -d --build
```

기본 바인딩은 `0.0.0.0:8080`, SQLite 파일은 `tetris.db`입니다. 환경변수는 [설정과 환경변수](configuration.md)에 정리되어 있습니다.

로컬 서버를 바라보게 클라이언트를 실행합니다.

```bash
TETRIS_API_URL=http://127.0.0.1:8080 cargo run
```

## 빌드와 검증

코드를 변경하면 커밋 전에 아래 명령을 모두 실행합니다.

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

문서·워크플로만 바꾼 경우에도 같은 명령을 실행하고, 셸/YAML 문법 검사를 덧붙입니다.

```bash
bash -n scripts/*.sh
ruby -ryaml -e 'ARGV.each { |f| YAML.load_file(f); puts "ok #{f}" }' .github/workflows/*.yml
```

## macOS 앱 번들 로컬 빌드

```bash
./scripts/bundle-macos.sh
open dist/Tetris.app
```

서명·공증 옵션은 [릴리스](release.md)에 있습니다.

## 데이터 디렉터리

| 항목 | 경로 |
| --- | --- |
| 설정 | `~/Library/Application Support/gpui-tetris/settings.json` |
| 기록 | `~/Library/Application Support/gpui-tetris/records.json` |
| 플레이어 ID | `~/Library/Application Support/gpui-tetris/player_id.txt` |

디렉터리를 바꾸려면 `TETRIS_DATA_DIR`을 설정합니다. 개발 실행과 앱 번들은 같은 디렉터리를 공유하므로,
테스트 중에는 별도 `TETRIS_DATA_DIR`을 지정하는 것을 권장합니다.

```bash
TETRIS_DATA_DIR=/tmp/gpui-tetris-dev cargo run
```

## 디버깅 메모

- 클라이언트가 순위표나 점수 업로드에 실패하면 메뉴·순위표·설정 화면에 표시되는 `Server:` 값을 먼저 확인합니다.
  `not configured`면 빌드 시 `TETRIS_API_URL`이 주입되지 않은 것입니다.
- `settings.json`에 저장된 **Server URL**이 있으면 빌드 기본값보다 우선합니다. 예전에 잘못된 주소를 저장했다면 설정 화면에서 고치거나 파일에서 `server_url`을 지웁니다.
- 서버 로그는 `tetris-server listening on ...` 형태로 stderr에 출력됩니다.
- `fly.toml`의 `mounts.source = "data"`는 기존 Fly 볼륨 이름과 일치해야 합니다. 이름을 바꾸면 빈 볼륨이 붙어 순위표가 초기화된 것처럼 보입니다. [운영](operations.md)
- `.env`를 수정했는데 빌드 결과가 그대로라면 `cargo build`가 빌드 스크립트를 다시 실행했는지 확인하고 `touch build.rs`를 실행합니다.

## 관련 문서

- [설정과 환경변수](configuration.md)
- [테스트](testing.md)
- [릴리스](release.md)
- [서버 운영](operations.md)
- [GitHub 작업 규칙](git-workflow.md)
