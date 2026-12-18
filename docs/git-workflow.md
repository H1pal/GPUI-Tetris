# GitHub 작업 규칙

## 이슈

- 제목에는 유형과 구체적인 변경을 적습니다. 한국어 또는 영어로 50자 이내에 작성하고 마침표는 생략합니다. 예시는 `[Feature] 리플레이 재생 속도 조절 추가`, `[Bug] 게임 종료 후 점수 중복 제출 수정`입니다.
- GitHub의 이슈 양식을 선택하고 필수 항목을 `~합니다`체로 채웁니다. 버그에는 발생 플랫폼, 재현 절차, 기대 동작과 실제 동작을 적습니다. 기능과 개선 요청에는 현재 문제, 제안하는 변경과 기대 효과를 적습니다. 빈 이슈를 사용할 때는 작업 내용, 목적, 체크리스트를 포함합니다.
- 이슈 하나에 관련된 작업만 담고 담당자가 정해지면 Assignee로 지정합니다.
- 라벨이 존재하는 경우에 작업 유형, 우선순위, 작업량을 각각 기록합니다. 
- 이슈 본문은 `.github/ISSUE_TEMPLATE/`에서 다음 양식에 따라서 작성합니다.
  - 기능 구현: `feature_request.md`
  - 기능 개선: `enhancement.md`
  - 오류 및 예기치 못한 동작: `bug_report.md`

| 항목 | 값 |
| --- | --- |
| 유형 (`type`) | `feature`, `bug`, `refactor`, `docs`, `chore`, `enhancement`, `test`, `hotfix`. 버그·문서·개선에는 기존 `bug`, `documentation`, `enhancement` 라벨을 사용할 수 있습니다. |
| 우선순위 (`priority`) | `critical`(즉시), `high`(높음), `medium`(보통), `low`(낮음) |
| 작업량 (`size`) | `XS`(4시간 이내), `S`(1~2일), `M`(3~5일), `L`(1~2주), `XL`(2주 이상, 분할 검토) |

## 브랜치

| 브랜치 | 용도 및 PR 대상 |
| --- | --- |
| `main` | 기본 브랜치이자 배포 기준입니다. 일반 배포는 `develop`에서 `main`으로 PR을 엽니다. |
| `develop` | 일반 작업 브랜치의 출발점이자 PR 대상입니다. |
| `feature/*`, `fix/*`, `refactor/*` | 기능 추가, 버그 수정, 리팩터링에 사용합니다. |
| `docs/*`, `chore/*`, `test/*` | 문서, 유지보수 설정, 테스트 작업에 사용합니다. |
| `hotfix/*` | 운영 긴급 수정은 `main`에서 시작해 `main`으로 PR을 엽니다. 반영한 수정은 `develop`에도 PR로 반영합니다. |
| `release/v<버전>` | 배포 준비를 별도로 진행할 때 `develop`에서 시작해 `main`으로 PR을 엽니다. 예시는 `release/v0.1.0`입니다. |

작업 브랜치는 이슈와 1:1로 연결합니다. 이름은 `<유형>/#<이슈번호>-<영문-요약>`으로 작성하며, 요약에는 소문자 kebab-case를 사용합니다. 릴리스 준비 브랜치는 이름에 버전을 사용하고 PR에서 관련 이슈를 연결합니다.

```bash
git fetch origin
git switch -c 'feature/#123-replay-speed' origin/develop
```

## 커밋

메시지 형식은 `<type>: <subject>`입니다. 제목에는 변경을 구체적으로 나타내는 짧은 구절을 사용합니다. 한국어 또는 영어로 50자 미만으로 작성하고 마침표, 쉼표, 스코프, 이슈 번호는 생략합니다. Codex가 작성하는 커밋 제목은 한국어를 사용합니다.

| 타입 | 용도 |
| --- | --- |
| `feat`, `fix` | 기능 추가, 버그 수정 |
| `docs`, `style` | 문서 수정, 코드 포맷 변경. UI 동작이나 외형 변경은 작업에 맞춰 `feat` 또는 `fix`를 사용합니다. |
| `refactor`, `perf` | 동작을 유지하는 구조 개선, 성능 개선 |
| `chore`, `ci` | 빌드·설정 변경, CI/CD 변경 |
| `revert`, `merge` | 기존 커밋 되돌리기, 브랜치 병합 |

```text
feat: 리플레이 재생 속도 조절 추가
fix: 게임 종료 후 점수 중복 제출 방지
docs: GitHub 작업 규칙 추가
```

관련된 변경을 한 단위로 묶어 작업 중에도 주기적으로 커밋합니다. 각 커밋을 되돌렸을 때도 빌드와 실행이 가능하도록 나눕니다. 버그 수정인 `fix` 커밋에는 이 되돌리기 기준을 적용하지 않습니다.

코드를 변경했다면 커밋 전에 로컬 포맷 검사, 린트와 테스트를 실행합니다. 클라이언트를 포함한 아래 검증 명령은 macOS 기준입니다. GitHub Actions는 `develop`과 `main` 대상 PR 및 두 브랜치에 대한 push에서 클라이언트와 서버를 검사합니다. [CI 워크플로](../.github/workflows/ci.yml)

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Pull Request

- 제목은 `[태그] 변경 요약 (#이슈번호)` 형식으로 50자 미만으로 작성합니다. 태그는 `[Feature]`, `[Fix]`, `[Refactor]`, `[Chore]`, `[Docs]`, `[Test]` 중 하나를 사용합니다. 예시는 `[Feature] 리플레이 재생 속도 조절 추가 (#123)`입니다.
- PR 하나는 이슈 하나를 다룹니다. 변경 파일이 10개 이상이면 분할을 검토하고, 리뷰에 30분 이내가 걸리는 크기를 목표로 합니다.
- 기본적으로 Draft로 열고 진행 중인 부분과 필요한 피드백을 적습니다. 로컬 검증과 CI가 통과하면 `Ready for review`로 전환합니다. 담당 영역의 코드 오너나 전문가를 포함해 리뷰어를 최소 1명 지정하고 승인 후 병합합니다.
- 본문에 변경 목적, 구현 내용, 리뷰어가 재현할 수 있는 테스트 절차를 적습니다. UI 변경에는 전후 화면을, 성능 개선에는 측정 결과를 첨부합니다. 호환성이 달라지면 영향을 받는 동작을 명시합니다.
- PR 본문 양식은 `.github/PULL_REQUEST_TEMPLATE.md`에 따릅니다.

GitHub는 기본 브랜치인 `main`을 대상으로 하는 PR에서 `Resolve #123` 같은 종료 키워드를 처리합니다. `develop` 대상 PR에도 이슈 번호를 기록하고 `main` 반영 후 이슈 상태를 확인합니다. [GitHub 이슈 연결 규칙](https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/linking-a-pull-request-to-an-issue)

병합은 Squash Merge를 기본으로 하고, 합쳐진 커밋 제목도 커밋 형식에 맞춥니다. 독립적인 커밋을 선형으로 남길 때는 Rebase Merge를, 브랜치 이력을 보존해야 할 때는 Merge Commit을 사용합니다. 충돌이 나면 PR 대상 브랜치의 최신 변경을 작업 브랜치에 merge 또는 rebase한 뒤 검증하고 push합니다. 이미 push한 작업 브랜치를 rebase했다면 원격 변경을 확인하고 `git push --force-with-lease`를 사용합니다.

## 배포

`main`에 push하면 클라이언트와 서버 CI가 통과한 뒤 운영 서버가 배포됩니다. macOS 앱을 릴리스할 때는 `main`의 `Cargo.toml` 버전에 맞는 `v<버전>` 태그를 push합니다. [macOS 릴리스 절차](../README.md#github-release-자동화)
