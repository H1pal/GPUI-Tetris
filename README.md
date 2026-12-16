# GPUI Tetris

GPUI 기반 데스크톱 테트리스 클라이언트와 온라인 순위표 서버(Axum + SQLite)를 함께 포함한 워크스페이스입니다.

## 기능

- 메뉴: 게임 시작 / 온라인 순위표 / 기보(게임 기록) / 설정 / 종료
- 테트리스: 7-bag, 고스트 블록, 홀드, 다음 블록 미리보기(1/3/5), 하드 드롭, 소프트 드롭
- 고정 timestep(60Hz) 시뮬레이션 + 시드 + 입력 이벤트 기반 리플레이
- 게임 종료 시 로컬 기록 저장, 최고 점수 갱신, 온라인 순위표 제출(실패 시 로컬 보관 후 재시도)
- 온라인 순위표: 플레이어별 최고 점수 순위, 내 플레이어 순위, 내 IP 기준 최고 점수 순위
  - IP 원본은 저장하지 않고 서버 salt가 적용된 SHA-256 해시만 저장
- 설정: 닉네임, 서버 URL, 고스트 표시, 미리보기 개수, 시작 레벨, 리플레이 자동 저장, 테마(기본/고대비), 키 바인딩 변경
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
TETRIS_API_URL=http://127.0.0.1:8080 cargo run
```

설정 파일은 macOS 기준 `~/Library/Application Support/gpui-tetris/`에 저장됩니다.
`TETRIS_DATA_DIR`로 저장 디렉터리를 변경할 수 있습니다.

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
