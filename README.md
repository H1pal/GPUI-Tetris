# GPUI Tetris

GPUI 기반 데스크톱 테트리스 클라이언트와 온라인 순위표 서버(Axum + SQLite)를 함께 포함한 워크스페이스입니다.

## 문서

| 문서 | 내용 |
| --- | --- |
| [개발 환경](docs/development.md) | 요구 사항, 로컬 실행, 디버깅, 데이터 디렉터리 |
| [설치](docs/installation.md) | Homebrew tap·curl 설치 스크립트·수동 zip, 업그레이드, 문제 해결 |
| [설정과 환경변수](docs/configuration.md) | 서버 URL 우선순위, `.env` 문법, 서버·CI 설정 |
| [테스트](docs/testing.md) | 테스트 구조, 실행 명령, 수동 QA 체크리스트 |
| [릴리스](docs/release.md) | 릴리스 브랜치 정책, macOS 번들·서명·공증, 사용자 업데이트 |
| [서버 운영](docs/operations.md) | Fly.io 배포, 상태·로그, 장애 대응, 롤백 |
| [GitHub 작업 규칙](docs/git-workflow.md) | 이슈·브랜치·커밋·PR 명명 규칙과 작업 순서 |
| [보안 정책](SECURITY.md) | 취약점 신고, 비밀값 관리, 신뢰 모델 |
| [에이전트 지침](AGENTS.md) | 작업 순서와 완료 기준 |

반복 절차는 `.opencode/skills/`에 있습니다: `issue-pr-flow`, `rust-verify`, `macos-release`, `server-deploy`.

## 설치 (macOS)

macOS 11(Big Sur) 이상에서 동작하는 universal 앱입니다.

### Homebrew

```bash
brew tap H1pal/tetris
brew trust H1pal/tetris   # Homebrew 7 이상에서 필요
brew install --cask gpui-tetris
```

업그레이드: `brew update && brew upgrade --cask gpui-tetris`

### curl 설치 스크립트

```bash
curl -fsSL https://raw.githubusercontent.com/H1pal/GPUI-Tetris/main/install.sh | sh
```

특정 버전·설치 경로 지정:

```bash
curl -fsSL https://raw.githubusercontent.com/H1pal/GPUI-Tetris/main/install.sh \
  | sh -s -- --version 0.1.3 --dir "$HOME/Applications" --open
```

두 방법 모두 `/Applications/Tetris.app`에 설치하며 `~/Library/Application Support/gpui-tetris/`의 설정·기록은 유지합니다.
Gatekeeper 안내, 옵션, 삭제, 문제 해결은 [설치](docs/installation.md)를 참고합니다.

## 기능

- 메뉴: 게임 시작 / 온라인 순위표 / 기보(게임 기록) / 설정 / 종료
- 테트리스: 7-bag, 고스트 블록, 홀드, 다음 블록 미리보기(1/3/5), 하드 드롭, 소프트 드롭
- 고정 timestep(60Hz) 시뮬레이션 + 시드 + 입력 이벤트 기반 리플레이
- 게임 종료 시 로컬 기록 저장, 최고 점수 갱신, 온라인 순위표 제출(실패 시 로컬 보관 후 재시도)
- 온라인 순위표: 플레이어별 최고 점수 순위, 내 플레이어 순위, 내 IP 기준 최고 점수 순위
  - IP 원본은 저장하지 않고 서버 salt가 적용된 SHA-256 해시만 저장
- 설정: 닉네임, 서버 URL, 고스트 표시, 미리보기 개수, 시작 레벨, 리플레이 자동 저장, 테마(기본/고대비), 키 바인딩 변경
- 업데이트 알림: 앱 시작 시 GitHub Releases 최신 버전 확인, 메뉴 배너에서 릴리스 페이지 열기·버전 건너뛰기, 설정 화면에서 수동 확인
- 리플레이: 재생/일시정지, 재시작, 1x/2x/4x 배속

## 기본 조작

| 키 | 동작 |
| --- | --- |
| `A` / `D` | 반시계 / 시계 방향 회전 |
| `W` | 소프트 드롭 (누르는 동안 가속) |
| `S` | 하드 드롭 |
| `Space` | 홀드 |
| `←` / `→` | 좌우 이동 |
| `Esc` | 일시정지 / 뒤로 가기 |
| `Enter` | 게임 시작 / 재시작 |

키 바인딩은 설정 화면에서 변경할 수 있습니다.

## 로컬 실행

### 서버

```bash
cargo run -p tetris-server
```

환경 변수:

| 변수 | 기본값 | 설명 |
| --- | --- | --- |
| `TETRIS_BIND` | `0.0.0.0:8080` | 바인딩 주소 |
| `TETRIS_DB` | `tetris.db` | SQLite 파일 경로 |
| `TETRIS_IP_SALT` | 개발용 기본값 | IP 해시 salt (운영 시 반드시 변경) |
| `TETRIS_TRUST_PROXY` | `false` | 리버스 프록시 뒤에서 `X-Forwarded-For`/`X-Real-IP` 신뢰 여부 |

### 클라이언트

```bash
cp .env.example .env   # TETRIS_API_URL=https://... 로 수정
cargo run
# 로컬 서버를 사용할 때
TETRIS_API_URL=http://127.0.0.1:8080 cargo run
```

서버 URL은 소스 코드에 하드코딩하지 않습니다. `build.rs`가 컴파일 시점에
`TETRIS_API_URL`을 읽어 바이너리에 기본값으로 주입합니다.

1. 프로세스 환경변수 `TETRIS_API_URL` (CI·릴리스 빌드)
2. 저장소 루트의 `.env` 파일 (로컬 개발, git에 커밋되지 않음)
3. 둘 다 없으면 빈 값 → 앱은 “not configured”로 표시하고 업로드·순위표 요청 시 안내합니다.

`.env`는 `KEY=value` 형식만 지원하며, `#` 주석(줄 전체 또는 공백 뒤 인라인),
따옴표, `export` 접두사를 허용합니다. 같은 키가 여러 번 나오면 마지막 값이 이깁니다.
프로세스 환경변수가 **설정되어 있으면** 빈 값이어도 `.env`보다 우선하므로,
`TETRIS_API_URL= cargo build`로 로컬 `.env`를 무시할 수 있습니다. `.env`를 빌드 후에
처음 만들었다면 `touch build.rs`로 다시 읽게 하세요.

실행 시에는 같은 변수가 다시 한 번 우선합니다. 즉
`TETRIS_API_URL=http://127.0.0.1:8080 cargo run`처럼 재빌드 없이 임시로 바꿀 수 있고,
셸 환경변수가 전달되지 않는 앱 번들은 빌드 시 주입된 값을 사용합니다. 앱 번들에서도
값을 바꾸려면 설정 화면의 **Server URL**을 사용합니다(설정 파일에 저장).

참고로 `settings.json`에 저장된 **Server URL** 값이 있으면 빌드 기본값보다 우선합니다.
설정 화면에서 한 번 바꾼 앱은 그 값으로 계속 동작합니다.

> 주의: 서버 URL은 비밀이 아닙니다. 데스크톱 바이너리에 포함되고 네트워크 요청에도
> 드러나므로, `.env`는 “코드에서 분리”를 위한 수단이지 값을 숨겨 주지는 않습니다.
> API 키처럼 실제 비밀 값은 서버(예: `FLY_API_TOKEN`)에만 두세요.

릴리스 워크플로는 저장소 변수 `TETRIS_API_URL`을 사용합니다. 없으면 배포를 중단합니다.

```bash
gh variable set TETRIS_API_URL --body https://gpui-test-soft-snowflake-7095.fly.dev
```

설정 파일은 macOS 기준 `~/Library/Application Support/gpui-tetris/`에 저장됩니다.
`TETRIS_DATA_DIR`로 저장 디렉터리를 변경할 수 있습니다.

## macOS 앱 배포

### 앱 번들 만들기

```bash
./scripts/bundle-macos.sh
open dist/Tetris.app
```

결과물:

- `dist/Tetris.app` — 실행 가능한 앱 번들
- `dist/Tetris-<version>.zip` — GitHub Release에 올릴 배포용 압축 파일

기본값은 현재 Mac의 아키텍처(Apple Silicon이면 arm64)만 빌드합니다. Intel Mac도
지원하려면 universal 바이너리로 빌드합니다.

```bash
UNIVERSAL=1 ./scripts/bundle-macos.sh
```

주요 환경 변수:

| 변수 | 기본값 | 설명 |
| --- | --- | --- |
| `VERSION` | `Cargo.toml`의 패키지 버전 | `CFBundleShortVersionString`과 zip 파일명 |
| `BUILD_NUMBER` | `1` | `CFBundleVersion` (릴리스마다 증가) |
| `SIGN_IDENTITY` | `-` (ad-hoc) | `codesign` 서명 ID |
| `UNIVERSAL` | `0` | `1`이면 arm64 + x86_64 universal 빌드 |
| `MIN_MACOS` | `11.0` | `LSMinimumSystemVersion` (현재 바이너리 최소 버전과 일치) |

앱 아이콘은 `assets/AppIcon.icns`를 사용합니다. 아이콘을 다시 만들려면:

```bash
python3 scripts/generate-icon.py
```

`Info.plist`에는 `io.github.h1pal.tetris` 번들 ID, 게임 카테고리, 고해상도 지원,
아이콘, 최소 macOS 버전이 포함됩니다. `CFBundleExecutable`은
`Contents/MacOS/Tetris`와 일치해야 합니다.

### 앱 실행과 종료

- 마지막 창을 닫거나 `Cmd+W`를 누르면 앱이 종료됩니다.
- `Cmd+Q` 또는 앱 메뉴의 **Quit Tetris**로 종료할 수 있습니다.
- 게임 기록과 설정은 개발용 실행과 앱 번들이 같은
  `~/Library/Application Support/gpui-tetris/`를 공유합니다.

### 서명 방식

기본 빌드는 **ad-hoc 서명**입니다. Apple Silicon은 서명이 없는 실행 파일을 거부하므로
ad-hoc 서명이라도 반드시 필요합니다. 다만 공증(notarization)이 없으므로 다른 사람이
다운로드한 앱은 Gatekeeper가 첫 실행을 막습니다. 이 경우 사용자에게 아래 방법을
안내하세요.

```text
Finder에서 Tetris.app 우클릭 → 열기
또는
xattr -dr com.apple.quarantine /Applications/Tetris.app
```

공개 배포용으로는 Apple Developer Program의 **Developer ID Application** 인증서로
서명하고 공증하는 것을 권장합니다.

```bash
SIGN_IDENTITY="Developer ID Application: Name (TEAMID)" ./scripts/bundle-macos.sh

ditto -c -k --keepParent dist/Tetris.app /tmp/Tetris-notarize.zip
xcrun notarytool submit /tmp/Tetris-notarize.zip \
  --apple-id "$APPLE_ID" \
  --password "$APPLE_APP_SPECIFIC_PASSWORD" \
  --team-id "$APPLE_TEAM_ID" \
  --wait
xcrun stapler staple dist/Tetris.app
spctl -a -vv dist/Tetris.app   # accepted 확인
```

공증 후에는 zip을 다시 만들어야 합니다. 서명 후 `Info.plist`나 번들 파일을 수정하면
서명이 깨지므로, 수정이 필요하면 번들부터 다시 만드세요.

### GitHub Release 자동화

`.github/workflows/release-macos.yml`은 `v*` 태그 push 또는 수동 실행 시 다음을 수행합니다.

1. 클라이언트 테스트
2. arm64 + x86_64 universal `.app` 빌드
3. ad-hoc 서명 또는 (시크릿이 있으면) Developer ID 서명 + 공증 + stapling
4. `Tetris-<version>.zip`을 워크플로 아티팩트로 업로드
5. 태그 실행이면 GitHub Release 생성 및 zip 첨부

릴리스 순서:

```bash
git switch main
git pull
git tag v0.1.3
git push origin v0.1.3
```

태그 버전과 `Cargo.toml`의 패키지 버전은 일치해야 합니다. 다르면 릴리스 워크플로가
중단됩니다. 수동 실행(`workflow_dispatch`)은 Release를 만들지 않고 아티팩트만
업로드합니다.

공증까지 자동화하려면 저장소의 **Settings → Secrets and variables → Actions**에 아래
시크릿을 등록합니다. 모두 없으면 ad-hoc 서명으로 빌드하고, 일부만 설정하면
설정 오류로 워크플로를 중단합니다.

| 시크릿 | 내용 |
| --- | --- |
| `APPLE_CERTIFICATE_BASE64` | Developer ID Application `.p12`를 base64 인코딩한 값 |
| `APPLE_CERTIFICATE_PASSWORD` | `.p12` 비밀번호 |
| `APPLE_ID` | Apple ID |
| `APPLE_APP_SPECIFIC_PASSWORD` | App Store Connect app-specific password |
| `APPLE_TEAM_ID` | Apple Developer Team ID |

```bash
# .p12를 base64로 만들기 (macOS)
base64 -i DeveloperID.p12 | pbcopy
```

서명/공증 없이 ad-hoc으로 배포할 때는 Release 노트에 우클릭 열기 또는 `xattr`
안내를 포함하세요.

## API

- `GET /healthz` — 헬스 체크
- `GET /api/v1/leaderboard?limit=50&player_id=<id>` — 상위 순위, 내 플레이어 순위, 내 IP 순위
- `POST /api/v1/runs` — 게임 결과 제출 (`run_id` 기준 중복 제출 방지)

## 테스트

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## 배포 (Docker)

```bash
export TETRIS_IP_SALT="$(openssl rand -hex 32)"
docker compose up -d --build
```

- 서버는 `8080` 포트로 노출되며 SQLite 데이터는 `tetris-data` 볼륨에 보관됩니다.
- HTTPS 종료는 앞단 리버스 프록시(Nginx/Caddy 등)에서 처리하고, 프록시 뒤라면 `TETRIS_TRUST_PROXY=true`를 설정하세요.
- 운영 환경에서는 반드시 `TETRIS_IP_SALT`를 비밀 값으로 설정하세요.

## 참고

서버는 현재 점수/라인/레벨/시간/이벤트 수 범위와 `run_id` 중복 여부를 검증합니다. 리플레이 이벤트를 서버에서 재시뮬레이션해 점수를 완전히 재검증하는 기능은 추가 보안 강화 단계로 남겨두었습니다.
