# 설치 (macOS)

GPUI Tetris는 macOS 11(Big Sur) 이상에서 동작하는 universal 앱(`arm64` + `x86_64`)입니다.
Homebrew, curl 설치 스크립트, 수동 zip 설치 중 하나를 선택할 수 있습니다.

세 가지 방법 모두 같은 `/Applications/Tetris.app`에 설치하며, 설정·기록·플레이어 ID는
`~/Library/Application Support/gpui-tetris/`에 보관되므로 설치 방법을 바꾸거나
업그레이드해도 유지됩니다.

## Homebrew (권장)

```bash
brew tap H1pal/tetris
brew trust H1pal/tetris   # Homebrew 7 이상에서 필요
brew install --cask gpui-tetris
```

Homebrew 7부터 공식 tap이 아닌 저장소는 명시적으로 신뢰해야 합니다. 전체 tap 대신
cask 하나만 신뢰하려면 `brew trust --cask h1pal/tetris/gpui-tetris`를 사용합니다.
이미 신뢰한 tap에 `brew trust`를 다시 실행해도 안전합니다.

- tap 저장소: https://github.com/H1pal/homebrew-tetris
- cask는 GitHub Releases의 `Tetris-<version>.zip`과 SHA-256을 고정해 검증합니다.
- 업그레이드:

  ```bash
  brew update
  brew upgrade --cask gpui-tetris
  ```

- 현재 설치 정보·caveats 확인:

  ```bash
  brew info --cask gpui-tetris
  ```

- 삭제:

  ```bash
  brew uninstall --cask gpui-tetris
  ```

  앱만 삭제되며 `~/Library/Application Support/gpui-tetris/`의 설정·기록은 남습니다.
  기록까지 지우려면 해당 디렉터리를 직접 삭제합니다.

### Gatekeeper 안내

현재 릴리스는 Apple Developer ID로 공증되지 않은 **ad-hoc 서명** 빌드입니다.
Homebrew로 설치한 뒤 첫 실행이 차단되면 Finder에서 `Tetris.app`을 우클릭 → **열기**를
선택하거나 아래 명령으로 quarantine 속성을 제거합니다.

```bash
xattr -dr com.apple.quarantine /Applications/Tetris.app
open /Applications/Tetris.app
```

Homebrew cask 설치 후에도 같은 안내가 caveats로 표시됩니다.

## curl 설치 스크립트

```bash
curl -fsSL https://raw.githubusercontent.com/H1pal/GPUI-Tetris/main/install.sh | sh
```

스크립트는 다음 순서로 동작합니다.

1. `uname -s`가 `Darwin`인지 확인하고 필요한 기본 도구(`curl`, `unzip`, `ditto`, `codesign`, `PlistBuddy`)를 확인합니다.
2. 인자가 없으면 GitHub API의 `/releases/latest`에서 최신 안정 릴리스 태그를 조회합니다.
3. `https://github.com/H1pal/GPUI-Tetris/releases/download/<tag>/Tetris-<version>.zip`을 임시 디렉터리에 내려받아 압축을 풉니다.
4. 번들의 `CFBundleShortVersionString`이 요청한 버전과 같은지, `codesign --verify --strict`를 통과하는지 확인합니다.
5. `Tetris`가 실행 중이면 중단하고 종료를 안내합니다.
6. 기존 `/Applications/Tetris.app`이 있으면 같은 디렉터리에 백업한 뒤 `ditto`로 새 앱을 설치하고, 실패하면 기존 앱을 복원합니다.
7. quarantine 속성을 제거하고 설치 경로·버전을 출력합니다.

### 옵션

| 옵션 | 설명 |
| --- | --- |
| `--version <버전>` | 특정 릴리스 설치. `0.1.3` 또는 `v0.1.3` 형식. 생략하면 최신 안정 릴리스 |
| `--dir <경로>` | 설치 디렉터리. 기본값 `/Applications` |
| `--open` | 설치 후 앱 실행 |
| `-h`, `--help` | 도움말 출력 |

환경 변수 `TETRIS_VERSION`, `TETRIS_INSTALL_DIR`도 각각 `--version`, `--dir`과 같은
역할을 합니다.

```bash
# 특정 버전 설치·다운그레이드
curl -fsSL https://raw.githubusercontent.com/H1pal/GPUI-Tetris/main/install.sh \
  | sh -s -- --version 0.1.3

# 관리자 권한 없이 홈 디렉터리에 설치하고 바로 실행
curl -fsSL https://raw.githubusercontent.com/H1pal/GPUI-Tetris/main/install.sh \
  | sh -s -- --dir "$HOME/Applications" --open
```

### 스크립트를 먼저 확인하고 실행

원격 스크립트를 파이프로 바로 실행하는 것이 부담스러우면 먼저 저장한 뒤 내용을 확인하고 실행합니다.

```bash
curl -fsSL https://raw.githubusercontent.com/H1pal/GPUI-Tetris/main/install.sh -o /tmp/install-tetris.sh
less /tmp/install-tetris.sh
sh /tmp/install-tetris.sh
```

### 수동 삭제

```bash
# 앱 종료 후
mv /Applications/Tetris.app ~/.Trash/
```

`~/Library/Application Support/gpui-tetris/`는 남아 있으며, 필요하면 함께 삭제합니다.

## 수동 zip 설치

자동 스크립트를 쓰지 않을 때는 GitHub Releases에서 zip을 직접 내려받아 교체합니다.

1. 실행 중인 앱을 종료합니다.
2. https://github.com/H1pal/GPUI-Tetris/releases 에서 최신 `Tetris-<버전>.zip`을 다운로드합니다.
3. 압축을 풀고 기존 `/Applications/Tetris.app`을 새 `Tetris.app`으로 교체합니다.
4. 첫 실행이 차단되면 Finder에서 우클릭 → 열기 또는 다음 명령을 실행합니다.

   ```bash
   xattr -dr com.apple.quarantine /Applications/Tetris.app
   ```

## 업그레이드 동작

- **앱 내 업데이트 알림**: 시작 시 최신 릴리스를 확인해 새 버전이 있으면 메뉴에 배너를 표시하고 릴리스 페이지를 엽니다. 설치는 위 방법 중 하나로 진행합니다.
- **Homebrew**: `brew update && brew upgrade --cask gpui-tetris`
- **curl**: 스크립트를 다시 실행하면 최신 릴리스를 확인해 교체합니다.
- **데이터**: `~/Library/Application Support/gpui-tetris/`의 설정·기록은 유지됩니다.
  `settings.json`의 `server_url`이 빌드 기본값보다 우선하므로 서버 주소가 바뀐 릴리스에서는 설정 화면에서 초기화하거나 `server_url`을 지워야 합니다.

## 문제 해결

| 증상 | 원인 | 조치 |
| --- | --- | --- |
| `Refusing to load cask ... from untrusted tap` | Homebrew 7+ 비공식 tap 미신뢰 | `brew trust H1pal/tetris` 후 다시 설치 |
| `Error: Cask 'gpui-tetris' is unavailable` | tap 미등록 | `brew tap H1pal/tetris` 후 다시 실행 |
| `brew`가 이전 버전을 유지함 | 로컬 tap 메타데이터가 오래됨 | `brew update` 후 `brew upgrade --cask gpui-tetris` |
| 첫 실행 시 “확인되지 않은 개발자” 경고 | ad-hoc 서명·미공증 빌드 | 우클릭 → 열기 또는 `xattr -dr com.apple.quarantine /Applications/Tetris.app` |
| `Tetris is running` 오류 | 앱이 실행 중 | 앱을 종료(`Cmd+Q`)한 뒤 다시 설치 |
| `/Applications` 쓰기 권한 오류 | 관리자 권한 없는 계정 | `--dir "$HOME/Applications"` 사용 또는 관리자 계정으로 실행 |
| `failed to query the latest release` | 네트워크 오류·GitHub API 제한 | 잠시 후 재시도하거나 `--version <버전>`으로 특정 릴리스 설치 |
| `failed to download` (404) | 존재하지 않는 버전·릴리스 자산 누락 | GitHub Releases에서 버전·자산 이름 확인 |
| `app version mismatch`·`failed code signature verification` | 손상된 다운로드·릴리스 자산 문제 | zip을 다시 받거나 이슈로 신고 |

## 관련 문서

- [릴리스](release.md)
- [설정과 환경변수](configuration.md)
- [테스트](testing.md)
