# 릴리스

macOS 앱 번들 생성, 서명·공증, GitHub Release 절차입니다. 릴리스는 `main` 기준으로 진행합니다.

## 버전 규칙

- 버전은 루트 `Cargo.toml`의 `version`이 기준입니다.
- 태그는 `v<버전>` 형식입니다. 예: `Cargo.toml`이 `0.2.0`이면 `v0.2.0`.
- 태그 버전과 `Cargo.toml` 버전이 다르면 릴리스 워크플로가 중단됩니다.
- 서버 패키지(`server/Cargo.toml`) 버전은 별도로 관리합니다.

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

## 릴리스 워크플로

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
git tag v0.2.0
git push origin v0.2.0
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
| Release 자산 | `gh release view v0.2.0 --json assets` |
| zip 내용 | `unzip -l dist/Tetris-0.2.0.zip` |
| 번들 서명 | `codesign --verify --strict --verbose=2 dist/Tetris.app` |
| 공증(Developer ID) | `spctl -a -vv dist/Tetris.app` — `accepted` |
| 주입된 서버 URL | `strings dist/Tetris.app/Contents/MacOS/Tetris \| rg gpui-test` |
| 앱 실행 | 다운로드한 앱 실행, 순위표·점수 업로드 확인 |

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
- [설정과 환경변수](configuration.md)
- [서버 운영](operations.md)
- [테스트](testing.md)
- [GitHub 작업 규칙](git-workflow.md)
