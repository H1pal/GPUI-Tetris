# 서버 운영

운영 서버는 Fly.io의 `gpui-test-soft-snowflake-7095` 앱으로 배포됩니다. 관련 설정은 `fly.toml`, `Dockerfile`, `.github/workflows/ci.yml`에 있습니다.

## 구성 요약

| 항목 | 값 |
| --- | --- |
| 앱 이름 | `gpui-test-soft-snowflake-7095` |
| 주 리전 | `nrt` |
| 내부 포트 | `8080`, `force_https = true` |
| 머신 | `min_machines_running = 0`, `auto_stop_machines = "stop"`, `auto_start_machines = true` |
| 볼륨 | 이름 `data` → `/data` |
| DB | `/data/tetris.db` (SQLite, WAL) |
| 헬스 체크 | `GET /healthz` (15초 간격) |
| 프록시 신뢰 | `TETRIS_TRUST_PROXY = "true"` |

`fly.toml`의 `[[mounts]] source = "data"`는 기존 Fly 볼륨 이름과 일치해야 합니다. 이름이 바뀌면 새 빈 볼륨이 붙어 순위표가 초기화된 것처럼 보입니다.

## 배포

`main`에 push하면 `ci.yml`의 `server`·`client` 잡이 통과하고, `changes` 잡이 서버 이미지 입력(`server/`, `Dockerfile`, `.dockerignore`, `fly.toml`, `Cargo.toml`, `Cargo.lock`) 변경을 감지한 경우에만 `deploy` 잡이 Fly.io에 배포합니다.

- 문서·`src/`만 바뀐 push와 클라이언트 패키지(`gpui-test`) 버전만 올린 커밋은 `deploy` 잡이 `skipped`됩니다.
- 이전 커밋을 알 수 없는 push(force push, 신규 브랜치, 얕은 이력)는 배포합니다.
- 강제 배포·롤백은 `ci.yml`의 `workflow_dispatch`(검사만 실행)가 아니라 아래 `flyctl deploy` 명령을 사용합니다.

```bash
flyctl deploy --remote-only --ha=false --strategy immediate --app gpui-test-soft-snowflake-7095
```

배포에 필요한 GitHub 시크릿:

| 시크릿 | 용도 |
| --- | --- |
| `FLY_API_TOKEN` | GitHub Actions에서 `flyctl` 인증 |

운영 환경변수(비밀값):

```bash
flyctl secrets set TETRIS_IP_SALT="$(openssl rand -hex 32)" --app gpui-test-soft-snowflake-7095
```

`TETRIS_IP_SALT`를 바꾸면 기존 IP 해시가 모두 달라져 IP 기반 순위가 초기화됩니다.
변경이 필요하면 영향 범위를 먼저 확인합니다.

## 상태·로그 확인

```bash
flyctl status --app gpui-test-soft-snowflake-7095
flyctl logs --app gpui-test-soft-snowflake-7095
curl -fsS https://gpui-test-soft-snowflake-7095.fly.dev/healthz
```

클라이언트 순위표 확인:

```bash
curl -fsS "https://gpui-test-soft-snowflake-7095.fly.dev/api/v1/leaderboard?limit=5"
```

## 장애 대응

| 증상 | 확인 | 조치 |
| --- | --- | --- |
| `/healthz` 실패 | `flyctl status`, `flyctl logs` | 머신 재시작·롤백 검토. DB 파일/볼륨 마운트 확인 |
| 첫 요청이 느림 | 머신이 `stopped`에서 깨어나는 중 | `min_machines_running = 0` 정책상 정상. 지속되면 설정 검토 |
| 순위표가 비어 보임 | 볼륨 이름 불일치, DB 경로 변경 | `fly.toml`의 `data` 볼륨과 `TETRIS_DB` 확인 |
| `database is locked` | 장시간 쓰기 충돌 | 로그에서 동시 요청 확인, 재시도 |
| 배포 직후 502 | 헬스 체크 대기 중 | 수십 초 후 재확인, 계속되면 로그 확인 |
| 앱에서 업로드 실패 | `Server:` 값, URL 응답 | 서버 상태와 클라이언트 서버 URL 설정 확인 |

### 롤백

1. `flyctl releases --app gpui-test-soft-snowflake-7095`로 이전 릴리스 이미지를 확인합니다.
2. 이전 이미지로 재배포하거나, 문제 커밋을 되돌린 PR을 `main`에 반영해 재배포합니다.
3. `/healthz`와 순위표를 다시 확인합니다.

DB 스키마는 서버 시작 시 `CREATE TABLE IF NOT EXISTS`로만 생성됩니다. 스키마 변경 시 이전 버전과의 호환성과 백업을 먼저 확인합니다.

```bash
flyctl ssh console --app gpui-test-soft-snowflake-7095
# 컨테이너 안에서 SQLite 파일 확인 후 백업
```

## 로컬 Docker 운영

```bash
export TETRIS_IP_SALT="$(openssl rand -hex 32)"
docker compose up -d --build
```

- `8080` 포트로 노출되며 SQLite 데이터는 `tetris-data` 볼륨에 보관됩니다.
- HTTPS 종료는 앞단 리버스 프록시에서 처리하고, 프록시 뒤라면 `TETRIS_TRUST_PROXY=true`를 설정합니다.
- 운영과 동일하게 `TETRIS_IP_SALT`는 비밀로 관리합니다.

## 관련 문서

- [설정과 환경변수](configuration.md)
- [릴리스](release.md)
- [테스트](testing.md)
- [보안 정책](../SECURITY.md)
- [GitHub 작업 규칙](git-workflow.md)
