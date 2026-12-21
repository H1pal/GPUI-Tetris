# 설정과 환경변수

클라이언트와 서버가 설정을 읽는 순서와 값을 바꾸는 방법을 정리합니다.
비밀값 취급 원칙은 [보안 정책](../SECURITY.md)을 참고합니다.

## 클라이언트 서버 URL 우선순위

앱이 실행 중에 사용하는 서버 URL은 아래 순서로 정해집니다. 위가 우선합니다.

| 순위 | 출처 | 설명 |
| --- | --- | --- |
| 1 | 런타임 환경변수 `TETRIS_API_URL` | 실행 프로세스에 설정된 값. 비어 있지 않을 때만 적용 |
| 2 | `settings.json`의 `server_url` | 설정 화면에서 바꾼 값. 저장된 파일이 있을 때 |
| 3 | 빌드 시 주입된 기본값 | `build.rs`가 컴파일 시 `TETRIS_DEFAULT_SERVER_URL`로 주입 |
| 4 | 없음 | URL이 빈 값이면 앱은 `not configured`로 표시하고 요청 전에 오류 반환 |

빌드 시 주입되는 기본값은 아래 순서로 정합니다.

| 순위 | 출처 | 설명 |
| --- | --- | --- |
| 1 | 빌드 환경변수 `TETRIS_API_URL` | **변수가 존재하면** 빈 값이어도 우선. 빈 값이면 `.env`를 읽지 않음 |
| 2 | 저장소 루트 `.env` | `TETRIS_API_URL=...` |
| 3 | 없음 | 경고(`cargo:warning`)와 함께 빈 값으로 빌드 |

- `TETRIS_API_URL= cargo build`처럼 빈 환경변수를 주면 로컬 `.env`를 의도적으로 무시할 수 있습니다.
- GitHub Actions의 PR에서는 저장소 변수가 없으면 `TETRIS_API_URL`이 빈 문자열로 전달됩니다.
- `.env`를 빌드 후에 처음 만들었다면 `touch build.rs`로 빌드 스크립트를 다시 실행합니다.

### `.env` 문법

지원 범위는 아래와 같습니다. `build_support/dotenv.rs` 구현과 `tests/dotenv_parsing.rs`가 기준입니다.

| 규칙 | 예시 |
| --- | --- |
| `KEY=value` | `TETRIS_API_URL=https://example.com` |
| 앞뒤 공백과 값 끝 `/` 제거 | `TETRIS_API_URL = https://example.com/ ` |
| `export` 접두사 허용 | `export TETRIS_API_URL=https://example.com` |
| 따옴표 허용 | `TETRIS_API_URL="https://example.com"` |
| 줄 전체 주석 | `# TETRIS_API_URL=...` |
| 공백 뒤 인라인 주석 | `TETRIS_API_URL=https://example.com # 운영` |
| URL fragment는 유지 | `TETRIS_API_URL=https://example.com/#section` |
| 같은 키가 여러 번 나오면 마지막 값 | 아래 줄이 위 줄을 덮어씀 |
| 빈 값은 그 키를 비움 | `TETRIS_API_URL=` |

### 실행 시 URL 바꾸기

```bash
# 일회성으로 로컬 서버 사용
TETRIS_API_URL=http://127.0.0.1:8080 cargo run

# 빌드 기본값을 무시하고 서버 URL 비우기
TETRIS_API_URL= cargo build
```

Finder/Dock에서 실행한 macOS 앱 번들은 셸 환경변수를 물려받지 않으므로 빌드 시 주입된 값이나
`settings.json`의 **Server URL**을 사용합니다.

## 서버 환경변수

| 변수 | 기본값 | 설명 |
| --- | --- | --- |
| `TETRIS_BIND` | `0.0.0.0:8080` | 바인딩 주소. 유효한 `IP:PORT`여야 함 |
| `TETRIS_DB` | `tetris.db` | SQLite 파일 경로 |
| `TETRIS_IP_SALT` | 개발용 기본값 | IP 해시 salt. 운영에서는 반드시 비밀로 설정 |
| `TETRIS_TRUST_PROXY` | `false` | `true`/`1`이면 `X-Forwarded-For`/`X-Real-IP`를 신뢰 |

`docker-compose.yml`은 `TETRIS_IP_SALT`가 없으면 시작하지 않습니다.

## CI·릴리스 설정

| 위치 | 이름 | 용도 |
| --- | --- | --- |
| GitHub 저장소 변수 | `TETRIS_API_URL` | 클라이언트 빌드에 주입. 릴리스 워크플로는 비어 있거나 http(s)가 아니면 중단 |
| GitHub 시크릿 | `FLY_API_TOKEN` | 서버 배포 |
| Fly.io secret | `TETRIS_IP_SALT` | 운영 IP 해시 salt. `flyctl secrets set`으로 설정 |
| GitHub 시크릿 | `APPLE_*` | 선택: Developer ID 서명·공증 |

저장소 변수 설정:

```bash
gh variable set TETRIS_API_URL --body https://gpui-test-soft-snowflake-7095.fly.dev
```

## 로컬 설정 파일

| 파일 | 위치 | 커밋 여부 |
| --- | --- | --- |
| `.env` | 저장소 루트 | 금지 (`.gitignore`에 포함) |
| 앱 설정 | `~/Library/Application Support/gpui-tetris/settings.json` | 금지 |
| 앱 기록 | `~/Library/Application Support/gpui-tetris/records.json` | 금지 |
| 플레이어 ID | `~/Library/Application Support/gpui-tetris/player_id.txt` | 금지 |

## 주의 사항

- 서버 URL은 비밀이 아닙니다. 바이너리에서 `strings`로 확인되고 네트워크 요청에도 드러나므로 `.env`는 코드 분리 수단입니다.
- `FLY_API_TOKEN`, `TETRIS_IP_SALT`, Apple 인증서·비밀번호는 GitHub Secrets 또는 Fly secrets에만 둡니다.
- `settings.json`에 저장된 기존 `server_url`은 빌드 기본값보다 우선하므로, 서버가 바뀌면 사용자 설정도 확인해야 합니다.
- `.env`나 설정 파일 내용을 이슈·PR·로그에 붙이지 않습니다.

## 관련 문서

- [개발 환경](development.md)
- [릴리스](release.md)
- [서버 운영](operations.md)
- [보안 정책](../SECURITY.md)
