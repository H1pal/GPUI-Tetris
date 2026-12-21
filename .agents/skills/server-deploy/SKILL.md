---
name: Server Deploy
description: Fly.io 서버 배포, 상태·로그 확인, 헬스 체크, 장애 대응과 롤백이 필요할 때 사용합니다. 운영 환경변수와 볼륨 주의사항을 확인합니다.
---

# Server Deploy

`docs/operations.md`의 절차를 실행 단위로 정리한 스킬입니다. 운영 서버는 Fly.io 앱 `gpui-test-soft-snowflake-7095`입니다.

## 1. 사전 확인

```bash
flyctl auth whoami
flyctl status --app gpui-test-soft-snowflake-7095
gh variable list
```

- `fly.toml`의 `app`과 `[[mounts]] source = "data"`를 변경하지 않았는지 확인합니다. 볼륨 이름이 바뀌면 빈 볼륨이 붙어 순위표가 초기화된 것처럼 보입니다.
- GitHub 시크릿 `FLY_API_TOKEN`이 설정되어 있어야 합니다.
- `TETRIS_IP_SALT`를 새로 설정하거나 바꾸면 기존 IP 해시가 모두 달라집니다. 변경 필요성을 먼저 확인합니다.

## 2. 배포

- 기본 경로: `main` push → `ci.yml`의 `server`·`client` 통과 → `deploy` 잡이 배포합니다.
- 수동 배포:

```bash
flyctl deploy --remote-only --ha=false --strategy immediate --app gpui-test-soft-snowflake-7095
```

- 배포 후 `/healthz`를 확인합니다.

```bash
for i in $(seq 1 10); do
  if curl -fsS https://gpui-test-soft-snowflake-7095.fly.dev/healthz; then
    exit 0
  fi
  sleep 3
done
```

- 사용자 확인 없이 운영 설정 변경, 시크릿 교체, 롤백을 하지 않습니다.

## 3. 상태와 로그

```bash
flyctl status --app gpui-test-soft-snowflake-7095
flyctl logs --app gpui-test-soft-snowflake-7095
flyctl releases --app gpui-test-soft-snowflake-7095
curl -fsS "https://gpui-test-soft-snowflake-7095.fly.dev/api/v1/leaderboard?limit=5"
```

- 첫 요청 지연은 `min_machines_running = 0`과 `auto_stop_machines = "stop"` 때문에 머신이 깨어나는 정상 동작일 수 있습니다.

## 4. 장애 대응

| 증상 | 확인 | 조치 |
| --- | --- | --- |
| `/healthz` 실패 | `flyctl status`, `flyctl logs` | 머신 재시작, 이미지 롤백, 볼륨 마운트 확인 |
| 순위표가 비어 보임 | 볼륨 이름, `TETRIS_DB` 경로 | `data` 볼륨과 `/data/tetris.db` 확인 |
| `database is locked` | 로그의 동시 요청 | 부하 확인 후 재시도 |
| 배포 직후 502 | 헬스 체크 대기 | 수십 초 후 재확인 |
| 앱 업로드 실패 | 클라이언트 `Server:` 값, URL 응답 | 서버 상태와 `TETRIS_API_URL` 확인 |

## 5. 롤백

1. `flyctl releases --app gpui-test-soft-snowflake-7095`에서 이전 릴리스 확인
2. 이전 이미지로 재배포하거나 문제 커밋을 되돌린 PR을 `main`에 반영해 재배포
3. `/healthz`와 순위표 재확인

스키마는 서버 시작 시 `CREATE TABLE IF NOT EXISTS`로만 생성됩니다. 스키마 변경 시 백업과 이전 버전 호환성을 먼저 확인합니다.

## 6. 로컬 Docker 확인

```bash
export TETRIS_IP_SALT="$(openssl rand -hex 32)"
docker compose up -d --build
```

- `TETRIS_IP_SALT`가 없으면 compose가 시작되지 않습니다.
- 리버스 프록시 뒤에서는 `TETRIS_TRUST_PROXY=true`를 설정합니다.

## 보고 형식

- 실행한 명령, 배포 결과, `/healthz` 응답, 확인한 순위표, 남은 위험을 기록합니다.
- `FLY_API_TOKEN`, `TETRIS_IP_SALT` 등 비밀값은 로그·PR에 출력하지 않습니다.
