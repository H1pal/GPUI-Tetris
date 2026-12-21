---
name: Issue PR Flow
description: 이 저장소에서 기능·버그·문서 작업을 이슈 → 브랜치 → 커밋 → PR → 리뷰 → 검증 순서로 진행할 때 사용합니다. 이슈 생성, 브랜치·커밋·PR 명명 규칙, 리뷰·CI 확인 절차를 적용합니다.
---

# Issue PR Flow

저장소 규칙 `AGENTS.md`와 `docs/git-workflow.md`를 실행 순서로 정리한 스킬입니다. 규칙과 이 스킬이 다르면 `docs/git-workflow.md`를 우선합니다.

## 0. 사전 확인

```bash
gh auth status
git status --short --branch
git fetch origin
```

- 작업 트리에 커밋하지 않은 사용자 변경이 있으면 먼저 확인하고 함부로 지우거나 덮지 않습니다.
- 현재 브랜치가 `main`·`develop`이면 작업 브랜치를 새로 만듭니다.

## 1. 이슈 만들기

- 작업 하나당 이슈 하나를 만듭니다. 기능·버그·리팩터링·문서·설정 변경 모두 해당합니다.
- `.github/ISSUE_TEMPLATE/`에서 양식을 고릅니다: `feature_request.yml`, `enhancement.yml`, `bug_report.yml`, 또는 빈 이슈.
- 제목은 `[유형] 변경 요약`, 50자 이내, 마침표 없음. 유형 태그는 `[Feature]`, `[Bug]`, `[Refactor]`, `[Docs]`, `[Chore]`, `[Test]`, `[Hotfix]` 중 하나입니다.
- 본문에 현재 상황, 제안 내용, **수용 기준 체크리스트**를 넣습니다.
- 라벨과 Assignee를 지정합니다. `priority`·`size` 라벨이 없으면 본문에 text로 적습니다.

```bash
gh issue create --title "[Docs] 변경 요약" --label documentation --assignee "@me" --body-file <file>
```

- 작업 중 범위가 바뀌면 코드보다 이슈의 수용 기준을 먼저 갱신합니다.

## 2. 브랜치 만들기

- `develop`에서 시작합니다. 운영 긴급 수정만 `main`에서 `hotfix/*`로 시작합니다.
- 이름은 `<유형>/#<이슈번호>-<영문-요약>` 형식, 소문자 kebab-case입니다.
- 브랜치와 이슈는 1:1입니다.

```bash
git switch develop
git pull --ff-only
git switch -c 'feature/#123-replay-speed' origin/develop
```

## 3. 구현과 커밋

- 커밋은 논리적 변경 단위로 나눕니다.
- 메시지는 `<type>: <subject>`, 50자 미만, 스코프·이슈 번호·마침표 없음.
- `type`은 `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `chore`, `ci`, `revert`, `merge` 중 하나입니다.
- 각 커밋은 되돌려도 빌드와 테스트가 통과해야 합니다. 단 `fix` 커밋은 예외입니다.
- 동작이 바뀌면 테스트를 같은 커밋 또는 직전 커밋에 포함합니다.
- 커밋 전 `rust-verify` 스킬의 검증을 실행합니다.

## 4. PR 만들기

- 제목은 `[태그] 변경 요약 (#이슈번호)`, 50자 미만.
- PR 하나는 이슈 하나만 다룹니다. 무관한 변경이 섞이면 별도 이슈·PR로 분리합니다.
- `.github/PULL_REQUEST_TEMPLATE.md`를 채웁니다: 변경 내용, 관련 이슈, 테스트 방법, 스크린샷(UI), 체크리스트, 기타 사항.
- 실행한 검증 명령과 결과를 적습니다. UI 변경은 전후 화면, 성능 개선은 수치를 첨부합니다.
- Breaking change와 마이그레이션 영향을 명시합니다.

```bash
git push -u origin HEAD
gh pr create --draft --base develop --head "$(git branch --show-current)" --title "[Docs] 변경 요약 (#6)" --body-file <file>
```

PR은 Draft로 열고 검증·CI 통과 후 `Ready for review`로 전환합니다.

## 5. 리뷰와 검증

- 자기 diff를 먼저 리뷰합니다.
  - 빈 값·경계값·오류 경로·네트워크 실패
  - 설정 파일·환경변수 우선순위 회귀
  - 새 테스트가 실제 실패를 잡는지
  - 문서와 코드의 불일치, 상대 링크 깨짐
- 지적은 원인 설명 → 수정 → 재현 테스트까지 마친 뒤 같은 PR에 반영합니다. 범위를 넘으면 별도 이슈로 만들고 PR에 링크합니다.
- CI를 기다리고 실패 로그를 읽습니다.

```bash
gh pr checks <번호> --watch --interval 15
gh run view <run-id> --job <job-id> --log-failed
```

## 6. 완료 전 확인

- [ ] 이슈 수용 기준 충족
- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] GitHub Actions CI 통과
- [ ] 관련 문서 갱신
- [ ] PR 본문에 검증 결과 기록

## 금지 사항

- `main`·`develop`에 직접 push하지 않습니다.
- 사용자 확인 없이 병합하지 않습니다.
- CI 실패 상태로 병합하지 않습니다.
- 비밀값과 로컬 설정 파일을 커밋하지 않습니다.
- 다른 사람 브랜치에 force push하지 않습니다. 본인 브랜치 rebase 후에는 `git push --force-with-lease`만 사용합니다.
