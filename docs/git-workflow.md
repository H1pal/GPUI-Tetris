# GitHub 작업 규칙

모든 작업은 **이슈 → 브랜치 → 커밋 → PR → 리뷰 → 검증 → 병합** 순서를 따릅니다.
아래 명명 규칙은 이슈, 브랜치, 커밋, PR 제목에 그대로 적용합니다.

## 명명 규칙 한눈에 보기

| 대상 | 형식 | 예시 | 제한 |
| --- | --- | --- | --- |
| 이슈 제목 | `[유형] 변경 요약` | `[Feature] 리플레이 재생 속도 조절 추가` | 50자 이내, 마침표 없음 |
| 브랜치 | `<유형>/#<이슈번호>-<영문-요약>` | `feature/#123-replay-speed` | 소문자 kebab-case, 이슈와 1:1 |
| 커밋 메시지 | `<type>: <subject>` | `feat: 리플레이 재생 속도 조절 추가` | 50자 미만, 스코프·이슈번호·마침표 없음 |
| PR 제목 | `[태그] 변경 요약 (#이슈번호)` | `[Feature] 리플레이 재생 속도 조절 추가 (#123)` | 50자 미만, 이슈 번호 필수 |

### 유형별 대응

| 작업 | 이슈 제목 태그 | 브랜치 접두사 | 커밋 type | PR 제목 태그 |
| --- | --- | --- | --- | --- |
| 기능 추가 | `[Feature]` | `feature/` | `feat` | `[Feature]` |
| 버그 수정 | `[Bug]` | `fix/` | `fix` | `[Fix]` |
| 리팩터링 | `[Refactor]` | `refactor/` | `refactor` | `[Refactor]` |
| 문서 | `[Docs]` | `docs/` | `docs` | `[Docs]` |
| 설정·빌드·CI | `[Chore]` | `chore/` | `chore` 또는 `ci` | `[Chore]` |
| 테스트 | `[Test]` | `test/` | `test` | `[Test]` |
| 성능 개선 | `[Refactor]` | `refactor/` | `perf` | `[Refactor]` |
| 운영 긴급 수정 | `[Hotfix]` | `hotfix/` | `fix` | `[Hotfix]` |
| 릴리스 | `[Release]` | `release/` | `chore` | `[Release]` |

## 이슈

- 제목에는 유형과 구체적인 변경을 적습니다. 한국어 또는 영어로 50자 이내에 작성하고 마침표는 생략합니다.
- 이슈 하나에는 목적 하나만 담고, 범위가 달라지면 코드보다 이슈의 수용 기준을 먼저 갱신합니다.
- 이슈 본문은 `.github/ISSUE_TEMPLATE/`의 양식에 따라 작성합니다.

| 이슈 종류 | 양식 | 필수 내용 |
| --- | --- | --- |
| 기능 구현 | `feature_request.md` | 대상 플랫폼, 기능 설명, 해결하려는 문제, 제안하는 해결 방법 |
| 기능 개선 | `enhancement.md` | 대상 플랫폼, 개선 분야, 현재 상황, 개선 제안, 기대 효과 |
| 버그 | `bug_report.md` | 발생 플랫폼, 재현 절차, 기대 동작, 실제 동작 |
| 빈 이슈 | 양식 없음 | 작업 내용, 목적, 수용 기준, 체크리스트 |

- 어떤 양식을 쓰든 **수용 기준**을 체크리스트로 남깁니다.
- 담당자가 정해지면 Assignee로 지정합니다.
- 라벨이 존재하는 경우 작업 유형, 우선순위, 작업량을 기록합니다. `type`·`priority`·`size` 라벨이 없으면 본문에 text로 적습니다.

| 항목 | 값 |
| --- | --- |
| 유형 (`type`) | `feature`, `bug`, `refactor`, `docs`, `chore`, `enhancement`, `test`, `hotfix`, `release`. 저장소에 있는 `bug`, `documentation`, `enhancement` 라벨과 `type: release` 라벨을 사용할 수 있습니다. |
| 우선순위 (`priority`) | `critical`(즉시), `high`(높음), `medium`(보통), `low`(낮음) |
| 작업량 (`size`) | `XS`(4시간 이내), `S`(1~2일), `M`(3~5일), `L`(1~2주), `XL`(2주 이상, 분할 검토) |

## 브랜치

| 브랜치 | 용도 및 PR 대상 |
| --- | --- |
| `main` | 기본 브랜치이자 배포 기준입니다. `develop`의 변경을 PR로 반영하고, 병합 후 서버가 자동 배포됩니다. |
| `develop` | 일반 작업 브랜치의 출발점이자 PR 대상입니다. `main`의 변경을 정기적으로 merge해 동기화합니다. |
| `feature/*`, `fix/*`, `refactor/*` | 기능 추가, 버그 수정, 리팩터링에 사용합니다. |
| `docs/*`, `chore/*`, `test/*` | 문서, 유지보수 설정, 테스트 작업에 사용합니다. |
| `hotfix/*` | 운영 긴급 수정은 `main`에서 시작해 `main`으로 PR을 엽니다. 반영한 수정은 `develop`에도 PR로 반영합니다. |
| `release/v<버전>` | 릴리스 준비가 필요할 때만 `develop`에서 시작하는 단명 브랜치입니다. `main`으로 PR하고 병합 후 태그를 만든 뒤 삭제합니다. 상시 배포 브랜치가 아닙니다. 예시는 `release/v0.1.1`입니다. |

- 작업 브랜치는 이슈와 1:1로 연결합니다. 이름은 `<유형>/#<이슈번호>-<영문-요약>` 형식이며 요약은 소문자 kebab-case로 씁니다.
- 릴리스 브랜치는 예외로 `release/v<버전>` 형식을 사용합니다. 예시는 `release/v0.1.1`이며, 이슈 번호 대신 버전을 씁니다.
- `main`에서 새 작업 브랜치를 만들지 않습니다. `hotfix/*`와 `release/*`만 예외입니다.
- 릴리스 준비 브랜치는 이름에 버전을 사용하고 PR에서 관련 이슈를 연결합니다.
- `release/*`는 상시 운영하지 않습니다. 릴리스가 끝나면 로컬·원격 브랜치를 삭제합니다.

```bash
git fetch origin
git switch -c 'feature/#123-replay-speed' origin/develop
```

### 릴리스 준비 브랜치

`release/v<버전>`은 배포 브랜치가 아니라 **릴리스 준비 브랜치**입니다. 브랜치 이름 예시는 `release/v0.1.1`입니다.

- 릴리스 이슈·PR은 `[Release]` 유형을 사용합니다. 예: 이슈 `[Release] v0.1.1 릴리스`, PR `[Release] v0.1.1 릴리스 (#123)`.
- 브랜치는 `develop`에서 시작해 `release/v0.1.1`처럼 만들고 `main`으로 PR합니다. 병합 후 `v0.1.1` 태그를 만듭니다.
- 릴리스 브랜치 push는 서버 배포나 앱 릴리스 트리거가 아닙니다.
- 배포는 `main` push(서버)와 `v<버전>` 태그 push(앱)로만 발생합니다.
- 자세한 절차, 핫픽스, 사용자 업데이트는 [릴리스](release.md)를 참고합니다.

## 커밋

메시지 형식은 `<type>: <subject>`입니다. 제목에는 변경을 구체적으로 나타내는 짧은 구절을 사용합니다. 한국어 또는 영어로 50자 미만으로 작성하고 마침표, 쉼표, 스코프, 이슈 번호는 생략합니다.

| 타입 | 용도 |
| --- | --- |
| `feat`, `fix` | 기능 추가, 버그 수정 |
| `docs`, `style` | 문서 수정, 코드 포맷 변경. UI 동작이나 외형 변경은 작업에 맞춰 `feat` 또는 `fix`를 사용합니다. |
| `refactor`, `perf` | 동작을 유지하는 구조 개선, 성능 개선 |
| `test` | 테스트 추가·수정 |
| `chore`, `ci` | 빌드·설정 변경, CI/CD 변경 |
| `revert`, `merge` | 기존 커밋 되돌리기, 브랜치 병합 |

```text
feat: 리플레이 재생 속도 조절 추가
fix: 게임 종료 후 점수 중복 제출 방지
docs: GitHub 작업 규칙 추가
```

- 관련 변경을 한 단위로 묶어 작업 중에도 주기적으로 커밋합니다.
- 각 커밋은 되돌렸을 때도 빌드와 테스트가 통과해야 합니다. 버그 수정 `fix` 커밋에는 이 기준을 적용하지 않습니다.
- 코드나 설정을 바꿨다면 커밋 전에 `AGENTS.md`의 검증 명령을 실행합니다. 실패하면 원인을 해결한 뒤 커밋합니다.

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

- GitHub Actions는 `develop`과 `main` 대상 PR 및 두 브랜치 push에서 클라이언트와 서버를 검사합니다. [CI 워크플로](../.github/workflows/ci.yml)

## Pull Request

- 제목은 `[태그] 변경 요약 (#이슈번호)` 형식으로 50자 미만으로 작성합니다. 태그는 위 **유형별 대응** 표를 따릅니다.
- PR 하나는 이슈 하나를 다루며, Draft로 열고 로컬 검증과 CI가 통과하면 `Ready for review`로 전환합니다.
- 변경 파일이 10개 이상이면 분할을 검토하고, 리뷰에 30분 이내가 걸리는 크기를 목표로 합니다.
- 본문은 `.github/PULL_REQUEST_TEMPLATE.md`를 따르고 아래를 채웁니다.

| 항목 | 요구 내용 |
| --- | --- |
| 변경 내용 | 무엇을 왜 바꿨는지 요약 |
| 관련 이슈 | `Resolves #N` 또는 `Closes #N`, 참고 이슈는 `See also #N` |
| 테스트 방법 | 실행한 명령, 단위·통합·수동 테스트 결과 |
| UI 변경 | 전후 스크린샷 |
| 성능 개선 | 측정 전후 수치 |
| 호환성 | Breaking change와 마이그레이션 영향 |
| 리뷰어 확인 | 재현 절차, 특히 주의할 부분 |

- 담당 영역의 코드 오너나 전문가를 포함해 리뷰어를 최소 1명 지정하고 승인 후 병합합니다.
- 병합 전에 자기 diff를 직접 리뷰하고 예외 상황, 설정 우선순위, 테스트 실패 포착 여부, 문서와 코드의 일치를 확인합니다.
- 리뷰에서 발견한 오류·예기치 못한 동작·품질 문제는 원인 설명 → 수정 → 재현 테스트까지 마친 뒤 같은 PR에 반영합니다. 범위를 넘는 문제는 별도 이슈로 만들고 PR에 링크합니다.
- 리뷰 지적에는 "수정함"이 아니라 어떻게 확인했는지를 남깁니다.

GitHub는 기본 브랜치인 `main`을 대상으로 하는 PR에서 `Resolve #123` 같은 종료 키워드를 처리합니다. `develop` 대상 PR에도 이슈 번호를 기록하고 `main` 반영 후 이슈 상태를 확인합니다. [GitHub 이슈 연결 규칙](https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/linking-a-pull-request-to-an-issue)

병합은 Squash Merge를 기본으로 하고, 합쳐진 커밋 제목도 커밋 형식에 맞춥니다. 독립적인 커밋을 선형으로 남길 때는 Rebase Merge를, 브랜치 이력을 보존해야 할 때는 Merge Commit을 사용합니다. 충돌이 나면 PR 대상 브랜치의 최신 변경을 작업 브랜치에 merge 또는 rebase한 뒤 검증하고 push합니다. 이미 push한 작업 브랜치를 rebase했다면 원격 변경을 확인하고 `git push --force-with-lease`를 사용합니다.

## 배포

배포 단위는 브랜치가 아니라 **`main`에 병합된 커밋과 `v<버전>` 태그**입니다.

| 대상 | 배포 시점 | 방법 |
| --- | --- | --- |
| 서버 | `main` push·merge 후 CI 통과하고 서버 이미지 입력이 바뀐 경우 | Fly.io 자동 배포 (`ci.yml`의 `deploy` 잡) |
| macOS 앱 | `v<버전>` 태그 push | GitHub Release 생성 및 zip 첨부 (`release-macos.yml`) |

- `release/*` 브랜치 push는 서버 배포나 앱 릴리스 트리거가 아닙니다.
- 문서·`src/`만 바뀐 `main` push와 클라이언트 패키지 버전만 올린 커밋은 `deploy` 잡이 `skipped`됩니다.
  `scripts/changed-server-image.sh`가 서버 이미지 입력(`server/`, `Dockerfile`, `.dockerignore`, `fly.toml`, `Cargo.toml`, `Cargo.lock`) 변경을 판별합니다.
- 강제 배포·롤백은 `ci.yml`의 `workflow_dispatch`가 아니라 `flyctl deploy`로 실행합니다.
- 서버 배포 확인·롤백은 [서버 운영](operations.md), 앱 릴리스·사용자 업데이트는 [릴리스](release.md)를 따릅니다.
- 태그는 한 번 push하면 변경하지 않습니다. 잘못된 태그는 삭제·재사용하지 말고 새 버전으로 다시 릴리스합니다.

## 관련 문서

- [개발 환경](development.md)
- [설정과 환경변수](configuration.md)
- [테스트](testing.md)
- [릴리스](release.md)
- [서버 운영](operations.md)
- [보안 정책](../SECURITY.md)
