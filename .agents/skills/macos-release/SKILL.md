---
name: macOS Release
description: macOS 앱 번들 생성, 서명·공증, 버전 태그와 GitHub Release를 준비하거나 검증할 때 사용합니다. 릴리스 전 체크리스트와 사후 확인 절차를 제공합니다.
---

# macOS Release

`docs/release.md`의 절차를 실행 단위로 정리한 스킬입니다. 릴리스는 `main` 기준으로만 진행합니다.

## 1. 사전 확인

```bash
git switch main
git pull --ff-only
git status --short
gh variable list
```

- 작업 트리에 커밋하지 않은 변경이 없어야 합니다.
- 저장소 변수 `TETRIS_API_URL`이 https URL이어야 합니다. 없으면 `gh variable set TETRIS_API_URL --body https://...`로 설정합니다.
- 릴리스할 변경이 모두 `main`에 있고 CI가 통과했는지 확인합니다.
- Apple 서명을 사용할 경우 `APPLE_*` 시크릿 5개가 모두 설정되었거나 모두 비어 있어야 합니다.

## 2. 버전 확인

- `Cargo.toml`의 `version`과 태그 `v<버전>`이 일치해야 합니다.
- 버전을 올리려면 별도 이슈·PR로 `Cargo.toml`을 먼저 수정합니다.
- 태그는 한 번 push하면 되돌리지 않습니다. 잘못된 태그는 새 버전으로 다시 릴리스합니다.

```bash
rg -n '^version = ' Cargo.toml
```

## 3. 로컬 검증과 번들 빌드

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

```bash
# 현재 아키텍처
./scripts/bundle-macos.sh

# universal
UNIVERSAL=1 ./scripts/bundle-macos.sh

# Developer ID 서명
SIGN_IDENTITY="Developer ID Application: Name (TEAMID)" ./scripts/bundle-macos.sh
```

번들 검증:

```bash
codesign --verify --strict --verbose=2 dist/Tetris.app
strings dist/Tetris.app/Contents/MacOS/Tetris | rg gpui-test-soft-snowflake
open dist/Tetris.app
```

Developer ID 서명 후 공증:

```bash
NOTARIZE_ZIP=/tmp/Tetris-notarize.zip
ditto -c -k --keepParent dist/Tetris.app "$NOTARIZE_ZIP"
xcrun notarytool submit "$NOTARIZE_ZIP" \
  --apple-id "$APPLE_ID" \
  --password "$APPLE_APP_SPECIFIC_PASSWORD" \
  --team-id "$APPLE_TEAM_ID" \
  --wait
xcrun stapler staple dist/Tetris.app
spctl -a -vv dist/Tetris.app
```

공증 후 zip을 다시 만듭니다. 서명 후 번들 파일을 수정하면 서명이 깨지므로 번들부터 다시 빌드합니다.

## 4. 릴리스 실행

- 태그 push:

```bash
git tag v0.2.0
git push origin v0.2.0
```

- 수동 실행(Release 생성 없이 아티팩트만):

```bash
gh workflow run release-macos.yml --ref main
gh run watch
```

- 사용자 확인 없이 태그 push, Release 생성, force push를 하지 않습니다.

## 5. 사후 검증

```bash
gh run list --workflow release-macos.yml --limit 5
gh release view v0.2.0 --json assets
unzip -l dist/Tetris-0.2.0.zip
```

- [ ] 워크플로 성공
- [ ] Release에 `Tetris-<version>.zip` 첨부
- [ ] `codesign --verify` 통과
- [ ] Developer ID면 `spctl -a -vv`가 `accepted`
- [ ] 앱 실행 후 순위표·점수 업로드 확인
- [ ] ad-hoc이면 릴리스 노트에 Gatekeeper 우회 안내 포함

## 문제 해결

| 오류 | 조치 |
| --- | --- |
| `repository variable TETRIS_API_URL` | 저장소 변수 설정 |
| `tag v... does not match Cargo.toml version` | 버전 또는 태그 수정 |
| `set all Apple signing secrets or none` | 시크릿 5개 모두 설정하거나 모두 삭제 |
| Gatekeeper 차단 | ad-hoc이면 우클릭 → 열기 안내, 공개 배포는 Developer ID |
| 앱에 `not configured` | 빌드 시 `TETRIS_API_URL` 주입 확인 |
