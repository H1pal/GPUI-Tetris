# 릴리스

macOS 앱 번들 생성, 서명·공증, GitHub Release 절차입니다. 릴리스는 `main` 기준으로 진행합니다.
이 문서는 릴리스 브랜치 정책, 서버 자동 배포와 클라이언트 태그 릴리스의 차이, 사용자 업데이트 절차도 함께 설명합니다.

## 버전 규칙

- 버전은 루트 `Cargo.toml`의 `version`이 기준입니다.
- 태그는 `v<버전>` 형식입니다. 예: `Cargo.toml`이 `0.2.0`이면 `v0.2.0`.
- 태그 버전과 `Cargo.toml` 버전이 다르면 릴리스 워크플로가 중단됩니다.
- 서버 패키지(`server/Cargo.toml`) 버전은 별도로 관리합니다.
- 이미 사용한 태그는 재사용하지 않습니다. 새 릴리스는 항상 새 버전으로 만듭니다.

## 배포 단위와 릴리스 브랜치

배포 단위는 브랜치가 아니라 **`main`에 병합된 커밋과 `v<버전>` 태그**입니다.

| 대상 | 배포 시점 | 배포 단위 |
| --- | --- | --- |
| 서버 | `main` push·merge 후 CI 통과, 서버 이미지 입력 변경 | `main` 커밋 (Fly.io 자동 배포) |
| macOS 앱 | `v<버전>` 태그 push | 태그와 GitHub Release 자산 |

`main`은 항상 배포 가능한 상태를 유지합니다. 문서·클라이언트만 바뀐 push는 서버를 재배포하지 않습니다. `release` 브랜치는 배포를 위한 상시 브랜치가 아니며,
릴리스 준비가 필요할 때만 만드는 **단명 준비 브랜치**입니다.

### 릴리스 브랜치 정책

| 브랜치·태그 | 역할 |
| --- | --- |
| `main` | 배포 기준입니다. 서버는 push 시 자동 배포됩니다. |
| `develop` | 기능·버그·문서 작업의 통합 브랜치이자 PR 대상입니다. |
| `release/v<버전>` | 선택 사항입니다. 버전 bump, 릴리스 노트, QA를 위한 단명 브랜치입니다. 예시는 `release/v0.1.1`입니다. |
| `hotfix/#<이슈번호>-<요약>` | 운영 긴급 수정입니다. `main`에서 시작합니다. |
| `v<버전>` 태그 | 실제 앱 배포 단위입니다. 한 번 push하면 변경하지 않습니다. |

**상시 `release` 브랜치를 사용하지 않는 이유**

| 문제 | 설명 |
| --- | --- |
| 이중 관리 | `main`과 `release`가 갈라져 같은 수정을 양쪽에 반영해야 합니다. |
| 핫픽스 누락 | 긴급 수정을 `main`에만 넣고 `release`에 빠뜨리기 쉽습니다. |
| 배포 기준 모호 | 실제 배포가 `main`인지 `release`인지 사람이 기억해야 합니다. |
| 태그 불일치 | 브랜치 최신 커밋과 배포 태그가 달라질 수 있습니다. |
| CI/CD 복잡도 | 어떤 브랜치 push가 서버 배포를 트리거하는지 규칙이 늘어납니다. |
| 재현성 저하 | 배포 버전을 태그가 아니라 브랜치 이력으로 추적해야 합니다. |

## 릴리스 유형과 절차

릴리스 작업은 이슈·PR 유형 `[Release]`와 `release/v<버전>` 브랜치를 사용합니다.
브랜치 이름 예시는 `release/v0.1.1`입니다. 버전 bump, 릴리스 노트, QA만 담고
기능 개발이나 무관한 수정은 넣지 않습니다.

- 릴리스 이슈 제목: `[Release] v0.1.1 릴리스`
- 릴리스 PR 제목: `[Release] v0.1.1 릴리스 (#123)`
- 브랜치: `release/v0.1.1` (`develop`에서 시작, `main`으로 PR)

1. `[Release]` 이슈를 만들고 `develop`에서 `release/v<버전>` 브랜치를 만듭니다.
2. 버전 bump, 릴리스 노트, 체크리스트를 갱신하고 로컬 검증을 실행합니다.
3. PR을 열어 리뷰와 CI를 거친 뒤 `main`에 병합합니다.
4. `main`에서 `v<버전>` 태그를 push해 앱 릴리스를 실행합니다.
5. `main`의 변경을 `develop`에 `[Release]` PR로 동기화하고 릴리스 브랜치를 삭제합니다.

```bash
git switch develop
git pull --ff-only
git switch -c release/v0.1.1

# Cargo.toml version bump, 릴리스 노트, 체크리스트만 수정합니다.
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

git push -u origin release/v0.1.1
gh pr create --base main --head release/v0.1.1 \
  --title '[Release] v0.1.1 릴리스 (#123)'

# PR 병합 후 태그를 만들고 릴리스 브랜치를 삭제합니다.
git switch main
git pull --ff-only
git tag v0.1.1
git push origin v0.1.1

git branch -D release/v0.1.1
git push origin --delete release/v0.1.1
```

릴리스 후에는 `main`의 변경을 `develop`에 `[Release]` PR로 반영해 버전과 릴리스 노트를 동기화합니다.
릴리스 브랜치 push는 서버 배포나 앱 릴리스 트리거가 아닙니다.

### 핫픽스

운영 긴급 수정은 `main`에서 시작하고, 수정과 패치 버전 bump를 함께 담아 `main`으로 PR합니다.

```bash
git switch main
git pull --ff-only
git switch -c 'hotfix/#124-score-fix'

# 수정과 테스트, Cargo.toml 패치 버전 bump를 함께 반영합니다.
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

git push -u origin HEAD
gh pr create --base main --title '[Hotfix] 점수 중복 제출 수정 (#124)'

# 병합 후 패치 태그를 만들고 main을 develop에 PR로 반영합니다.
git switch main
git pull --ff-only
git tag v0.1.2
git push origin v0.1.2
```

## 사전 조건

| 항목 | 확인 |
| --- | --- |
| `main` 상태 | 배포할 변경이 모두 `main`에 반영되고 CI가 통과함 |
| 서버 URL | 저장소 변수 `TETRIS_API_URL`이 https URL로 설정됨 |
| 로컬 검증 | `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` 통과 |
| 작업 트리 | 커밋하지 않은 변경이 없음 |

```bash
gh variable list
git status --short
```

## 서버 배포

서버는 `main` push·merge 후 `.github/workflows/ci.yml`의 `server`·`client` 검사가 통과하고,
서버 이미지 입력이 바뀐 경우에만 `deploy` 잡이 Fly.io에 자동 배포합니다.

| 항목 | 내용 |
| --- | --- |
| 트리거 | `main` push·merge 중 서버 이미지 입력 변경 |
| 배포 대상 | Fly.io 앱 `gpui-test-soft-snowflake-7095` |
| 헬스 체크 | `GET /healthz` |
| 필요한 시크릿 | GitHub `FLY_API_TOKEN`, Fly.io `TETRIS_IP_SALT` |

- `release/*` 브랜치 push로는 서버가 배포되지 않습니다.
- `changes` 잡이 `scripts/changed-server-image.sh`로 push 범위의 서버 이미지 입력 변경을 판별합니다.
- 서버 이미지 입력: `server/`, `Dockerfile`, `.dockerignore`, `fly.toml`, `Cargo.toml`, `Cargo.lock`
- 문서·`src/`만 바뀐 push와 클라이언트 패키지(`gpui-test`) 버전만 올린 커밋은 `deploy` 잡이 `skipped`됩니다.
- `Cargo.toml`·`Cargo.lock`의 다른 변경은 의존성·워크스페이스 영향일 수 있으므로 배포합니다.
- 이전 커밋을 알 수 없는 push(force push, 새 브랜치, 얕은 이력)도 배포합니다.
- 강제 배포나 롤백은 자동 배포를 기다리지 않고 아래 `flyctl deploy` 명령을 사용합니다.
  `ci.yml`의 `workflow_dispatch`는 검사만 실행하고 배포하지 않습니다.
- 배포 확인과 롤백은 [서버 운영](operations.md)을 따릅니다.

```bash
gh run list --branch main --limit 5
gh run view <run-id> --log | rg "server image changed|skipped"
flyctl status --app gpui-test-soft-snowflake-7095
flyctl logs --app gpui-test-soft-snowflake-7095
curl -fsS https://gpui-test-soft-snowflake-7095.fly.dev/healthz
```

## 클라이언트 릴리스 워크플로

`.github/workflows/release-macos.yml`은 `v*` 태그 push 또는 수동 실행(`workflow_dispatch`)으로 동작합니다.

1. `TETRIS_API_URL`이 비어 있지 않은 http(s) URL인지 확인
2. `cargo test -p gpui-test` 실행
3. 태그와 `Cargo.toml` 버전 일치 확인
4. `TETRIS_API_URL`을 빌드에 주입해 arm64 + x86_64 universal `.app` 빌드
5. Apple 시크릿 구성에 따라 ad-hoc 서명 또는 Developer ID 서명 + 공증
6. `Tetris-<version>.zip` 아티팩트 업로드
7. 태그 실행이면 GitHub Release 생성 및 zip 첨부 (수동 실행은 Release를 만들지 않음)

### 태그 릴리스

```bash
git switch main
git pull --ff-only
git tag v0.1.1
git push origin v0.1.1
```

태그는 한 번 push하면 되돌리지 않습니다. 잘못된 태그를 push했다면 삭제 후 재태그하지 말고, 새 버전으로 다시 릴리스합니다.

### 수동 실행

```bash
gh workflow run release-macos.yml --ref main
gh run watch
```

배포 전 번들만 확인할 때 사용합니다. Release와 태그는 만들지 않습니다.

## 로컬 앱 번들 빌드

```bash
./scripts/bundle-macos.sh
open dist/Tetris.app
```

결과물:

- `dist/Tetris.app` — 실행 가능한 앱 번들
- `dist/Tetris-<version>.zip` — 배포용 압축 파일

| 환경 변수 | 기본값 | 설명 |
| --- | --- | --- |
| `VERSION` | `Cargo.toml` 패키지 버전 | `CFBundleShortVersionString`과 zip 파일명 |
| `BUILD_NUMBER` | `1` | `CFBundleVersion` |
| `SIGN_IDENTITY` | `-` (ad-hoc) | `codesign` 서명 ID |
| `UNIVERSAL` | `0` | `1`이면 arm64 + x86_64 universal 빌드 |
| `MIN_MACOS` | `11.0` | `LSMinimumSystemVersion` |
| `TETRIS_API_URL` | `.env` 값 | 빌드 시 주입할 기본 서버 URL |

```bash
UNIVERSAL=1 ./scripts/bundle-macos.sh
SIGN_IDENTITY="Developer ID Application: Name (TEAMID)" ./scripts/bundle-macos.sh
```

앱 아이콘은 `assets/AppIcon.icns`를 사용합니다.

```bash
python3 scripts/generate-icon.py
```

## 서명과 공증

### 기본(ad-hoc)

Apple 시크릿이 없으면 ad-hoc 서명으로 빌드합니다. Apple Silicon은 서명 없는 실행 파일을 거부하므로
ad-hoc 서명이라도 필요하지만, 공증이 없어 다른 사람의 Mac에서는 Gatekeeper가 첫 실행을 막습니다.
릴리스 노트에 아래 안내를 포함합니다.

```text
Finder에서 Tetris.app 우클릭 → 열기
또는
xattr -dr com.apple.quarantine /Applications/Tetris.app
```

### Developer ID 서명·공증

저장소 **Settings → Secrets and variables → Actions**에 아래 시크릿을 모두 등록하거나 모두 비워 둡니다.
일부만 설정하면 설정 오류로 워크플로가 중단됩니다.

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

공증 후에는 zip을 다시 만들어야 합니다. 서명 후 `Info.plist`나 번들 파일을 수정하면 서명이 깨지므로
수정이 필요하면 번들부터 다시 만듭니다.

## 릴리스 후 검증

| 확인 항목 | 방법 |
| --- | --- |
| 워크플로 성공 | `gh run list --workflow release-macos.yml` |
| Release 자산 | `gh release view v0.1.1 --json assets` |
| zip 내용 | `unzip -l dist/Tetris-0.1.1.zip` |
| 번들 서명 | `codesign --verify --strict --verbose=2 dist/Tetris.app` |
| 공증(Developer ID) | `spctl -a -vv dist/Tetris.app` — `accepted` |
| 주입된 서버 URL | `strings dist/Tetris.app/Contents/MacOS/Tetris \| rg gpui-test` |
| 앱 실행 | 다운로드한 앱 실행, 순위표·점수 업로드 확인 |
| curl 스크립트 | `curl -fsSL https://raw.githubusercontent.com/H1pal/GPUI-Tetris/main/install.sh \| sh -s -- --version 0.1.1 --dir "$(mktemp -d)"` |
| Homebrew cask | `brew audit --cask H1pal/tetris/gpui-tetris`, `brew fetch --cask H1pal/tetris/gpui-tetris` |

### Homebrew tap 갱신

릴리스 자산 `Tetris-<버전>.zip`이 생성된 뒤 별도 저장소
[H1pal/homebrew-tetris](https://github.com/H1pal/homebrew-tetris)의
`Casks/gpui-tetris.rb`를 갱신합니다.

1. 릴리스 zip의 SHA-256을 계산합니다.

   ```bash
   gh release download v0.1.1 -p 'Tetris-0.1.1.zip' -D /tmp
   shasum -a 256 /tmp/Tetris-0.1.1.zip
   rm /tmp/Tetris-0.1.1.zip
   ```

2. tap 저장소의 `Casks/gpui-tetris.rb`에서 `version`과 `sha256`을 새 값으로 바꿉니다.

   ```ruby
   version "0.1.1"
   sha256 "<위에서 계산한 64자리 SHA-256>"
   ```

3. 커밋·push 후 검증합니다.

   ```bash
   brew update
   brew trust h1pal/tetris
   brew audit --cask H1pal/tetris/gpui-tetris
   brew fetch --cask H1pal/tetris/gpui-tetris
   brew upgrade --cask gpui-tetris
   ```

- cask의 다운로드 URL은 `v<version>/Tetris-<version>.zip` 패턴이므로 릴리스 자산 이름 규칙을 바꾸면 cask도 함께 수정합니다.
- 릴리스 워크플로는 다른 저장소에 쓰기 권한이 없어 tap 갱신은 수동으로 진행합니다. 자동화가 필요하면 별도 이슈에서 `TAP_GITHUB_TOKEN` 시크릿과 워크플로 단계를 설계합니다.
- 자세한 설치·업그레이드·문제 해결은 [설치](installation.md)를 참고합니다.

## 사용자 업데이트

현재 앱에는 자동 다운로드·설치 기능이 없습니다. 새 버전은 GitHub Releases에서 직접 내려받아 교체합니다.

### 새 버전 알림

앱은 시작 직후 백그라운드에서 GitHub Releases API(`/releases/latest`)로 최신 버전을 확인합니다.

- 최신 태그가 현재 버전(`Cargo.toml`의 `version`)보다 높으면 메뉴 화면에 `New version vX.Y.Z is available` 배너를 표시합니다.
- 배너의 `Open Releases`는 릴리스 페이지를 기본 브라우저로 엽니다. `Skip This Version`은 해당 버전을 `settings.json`의 `skipped_update_version`에 저장해 다시 알리지 않습니다.
- 더 새로운 버전이 나오면 건너뛴 버전이어도 다시 알립니다. 설정 화면의 `Reset Defaults`로도 건너뛰기 기록을 지울 수 있습니다.
- 설정 화면의 `Updates` 행에서 현재 확인 상태를 보고 클릭해 수동으로 다시 확인할 수 있습니다.
- 네트워크 오류·API 제한은 조용히 무시하며 앱 시작이나 게임을 막지 않습니다. draft·prerelease 응답은 알림 대상에서 제외합니다.
- 알림은 릴리스 페이지를 여는 것까지만 합니다. 다운로드·앱 교체는 아래 수동 절차로 진행합니다.

### 수동 업데이트 절차

1. 실행 중인 앱을 종료합니다.
2. GitHub Releases(https://github.com/H1pal/GPUI-Tetris/releases)에서 최신 `Tetris-<버전>.zip`을 다운로드합니다.
3. 압축을 풀고 기존 `Tetris.app`을 새 앱으로 교체합니다. 보통 `/Applications`에 둡니다.
4. 새 앱을 실행합니다.

- 설정·기록·플레이어 ID는 `~/Library/Application Support/gpui-tetris/`에 있으므로 앱을 교체해도 유지됩니다.
- `settings.json`에 저장된 `server_url`은 빌드 기본값보다 우선합니다. 서버 주소가 바뀐 릴리스는 설정 화면에서 서버 URL을 초기화하거나 `server_url`을 지워야 새 기본값이 적용됩니다.
- ad-hoc 서명 빌드는 다른 Mac에서 Gatekeeper가 첫 실행을 막을 수 있습니다. 릴리스 노트에 아래 안내를 포함합니다.

```text
Finder에서 Tetris.app 우클릭 → 열기
또는
xattr -dr com.apple.quarantine /Applications/Tetris.app
```

Sparkle 같은 자동 업데이트 설치기는 Developer ID 서명·공증과 appcast 구성이 필요하므로, ad-hoc 서명 배포를 유지하는 동안에는 적용하지 않습니다.
자동 설치가 필요해지면 서명·공증 체계와 함께 별도 이슈로 도입합니다.

## 문제 해결

| 증상 | 원인 | 조치 |
| --- | --- | --- |
| `repository variable TETRIS_API_URL` 오류 | 저장소 변수 미설정·형식 오류 | `gh variable set TETRIS_API_URL --body https://...` |
| `tag v... does not match Cargo.toml version` | 버전 불일치 | `Cargo.toml` 버전을 올리거나 올바른 태그 사용 |
| `set all Apple signing secrets or none` | Apple 시크릿 일부만 설정 | 5개 모두 설정하거나 모두 삭제 |
| Gatekeeper 차단 | ad-hoc 서명 | 우클릭 → 열기 또는 Developer ID 서명·공증 |
| 앱에서 `not configured` 표시 | 빌드에 `TETRIS_API_URL` 미주입 | 변수와 빌드 로그의 `cargo:warning` 확인 |

## 관련 문서

- [개발 환경](development.md)
- [설치](installation.md)
- [설정과 환경변수](configuration.md)
- [서버 운영](operations.md)
- [테스트](testing.md)
- [GitHub 작업 규칙](git-workflow.md)
