# zc

`zc`는 여러 AI 에이전트로 확장할 수 있도록 설계한 Rust CLI입니다.
에이전트별 실행 코드를 공통 인터페이스로 추상화해 새 에이전트를 추가해도 코드 리뷰와 커밋 메시지 생성 로직을 재사용할 수 있습니다.

## 지원 기능

- 에이전트별 커밋 메시지 생성
- 에이전트별 코드 리뷰
- macOS의 Touch ID 설정
- Gradle wrapper 업데이트
- Homebrew 일괄 업데이트
- SDKMAN 업데이트, 설치된 SDK 업그레이드 및 이전 버전 정리
- 릴리즈 태그 생성

## 설치

Rust 2024 에디션을 지원하는 Rust와 Cargo가 필요합니다. 저장소 루트에서 실행하세요.

```sh
cargo install --locked --path ./zc
zc --help
```

설치 전에 사용해 보려면 저장소 루트에서 `cargo run --locked --manifest-path zc/Cargo.toml -- --help`를 실행하세요.

## Git 작업

`commit`과 `review`를 사용하려면 `git`과 사용할 AI CLI (`codex` 또는 `pi`)가 `PATH`에 있어야 합니다. 해당 CLI 인증을 마친 뒤 작업할 Git 저장소에서 실행하세요.

### 커밋 메시지 작성

```sh
git add README.md
zc commit --dry-run
```

`--dry-run`은 스테이징한 변경 사항을 선택한 백엔드에 전달해 영어로 된 Conventional Commits 형식의 메시지를 생성하고 출력합니다. 스테이징한 변경 사항이 없으면 중단합니다.

실제로 커밋하려면 `zc commit`을 실행하세요. 메시지를 새로 생성한 뒤 `Create commit? [y/r/N]`에서 선택을 기다립니다.

| 입력           | 동작                                |
|----------------|-------------------------------------|
| `y`            | 표시된 메시지로 커밋                |
| `r`            | 같은 변경 사항으로 메시지 다시 생성 |
| `n` 또는 Enter | 취소                                |

메시지를 생성하는 동안 스테이징한 변경 사항이 달라지면 커밋을 중단합니다.

### 코드 리뷰

```sh
zc review
zc review --language en
```

선택한 백엔드에 스테이징 여부와 관계없이 현재 변경 사항과 Git이 아직 추적하지 않는 파일까지 검토하도록 요청합니다.

결과에는 우선순위(P0~P3)별 문제와 수정 제안, 요약이 포함됩니다. 기본 언어는 한국어 (`ko`)이며 `--language en`으로 영어를 선택할 수 있습니다.

### 공통 옵션

- `-b`, `--backend`로 백엔드를 선택할 수 있으며 기본값은 `codex`입니다.
- `-m`, `--model`로 모델을 지정할 수 있습니다.
- Codex는 두 명령 모두 읽기 전용 샌드박스에서 실행합니다.
- Pi는 일회성 출력 모드로 실행하며 세션을 저장하지 않습니다.
  두 명령 모두 확장과 MCP를 비활성화합니다.
  - 커밋 메시지 생성에서는 도구 사용을 비활성화합니다.
  - 리뷰에서는 `read`, `grep`, `find`, `ls`만 허용합니다.

| 명령        | Codex 기본 모델 | Pi 기본 모델 |
|-------------|-----------------|--------------|
| `zc commit` | `gpt-6.3-astra` | Pi 설정 사용 |
| `zc review` | `gpt-6.2-sol`   | Pi 설정 사용 |

## 릴리즈 태그

릴리즈할 Git 저장소에서 실행하세요.

기본 동작은 릴리즈 버전을 읽어 `v<version>` 주석 태그를 만들고 해당 태그만 `origin`에 푸시하는 것입니다.

아래 예시에서 필요한 명령 하나를 선택하세요.

```sh
zc tag-release
zc tag-release --no-push
zc tag-release 09:08:07 --remote upstream
zc tag-release --version 0.5.0
zc tag-release --version-source gradle-properties
```

### 버전 선택

- 기본 버전 소스 `gradle`은 저장소 루트에서 `./gradlew -q properties`를 실행해 출력의 `version:` 값을 읽습니다.
  Gradle wrapper가 없으면 `gradle -q properties`를 실행합니다.
- `--version-source gradle-properties`는 `gradle.properties`의 `version=` 값을 바로 읽습니다.
- `--version <VERSION>`을 지정하면 버전 소스를 읽지 않고 해당 값을 사용합니다.

### 태그 생성과 푸시

- 현재 브랜치가 `master`여야 하고, 작업 트리에 커밋하지 않은 변경 사항이나 추적되지 않은 파일이 없어야 합니다.
  같은 이름의 로컬 태그가 있으면 중단합니다.
- `HH:mm:ss`를 지정하면 오늘 날짜와 로컬 시간대 기준으로 태그 시각을 설정합니다.
- `--remote NAME`으로 푸시 대상 원격의 이름을 지정할 수 있습니다. 푸시 URL이 하나인 원격을 사용하세요.
  - 푸시 전에 원격의 `master`와 로컬 `HEAD`가 같은 커밋을 가리키고, 원격에 같은 이름의 태그가 없는지 확인합니다.
  - 푸시에 실패하면 로컬 태그 삭제를 시도하고 결과를 표시합니다.
- `--no-push`는 원격 확인을 건너뛰고 로컬 태그를 생성합니다.
  - 이후 태그를 올리려면 출력된 `git push` 명령을 실행하세요.
  - 같은 버전으로 `zc tag-release`를 다시 실행하면 로컬 태그가 이미 있어서 중단합니다.

## 여러 AI 에이전트를 지원하기 위한 확장 설계

[Backend](src/backends/mod.rs) 열거형은 커밋 메시지 생성과 코드 리뷰를 위한 두 메서드 `generate`와 `review`를 제공합니다.
각 메서드는 `--backend`로 선택한 에이전트의 모듈에 작업을 전달합니다.

현재 지원하는 에이전트는 Codex와 Pi입니다. 점선은 같은 구조로 추가할 수 있는 백엔드의 예입니다.

```mermaid
flowchart LR
    Commit["zc commit"] -->|generate| Backend["Backend"]
    Review["zc review"] -->|review| Backend
    Backend --> Codex["Codex"]
    Backend --> Pi["Pi"]
    Backend -.-> A["추가 에이전트 A"]
    Backend -.-> B["추가 에이전트 B"]
```

### 에이전트가 바뀌어도 재사용하는 로직

- **[커밋](src/commands/commit.rs)** — `zc`가 `git diff --cached` 결과를 프롬프트에 포함해 `Backend::generate`에 전달합니다.
  - 에이전트에는 도구를 사용하지 않고 커밋 메시지만 반환하도록 요청합니다.
  - `zc`는 제목이 비어 있거나 72자를 초과하면 메시지를 거부합니다.
  - 사용자가 승인하면 스테이징한 변경 사항을 다시 비교하고, 처음과 같을 때만 `zc`가 직접 `git commit`을 실행합니다.
- **[리뷰](src/commands/review.rs)** — `zc`는 리뷰 기준과 출력 언어를 담은 프롬프트를 `Backend::review`에 전달합니다.
  - Codex는 현재 작업 디렉터리의 변경 사항을 읽기 전용 샌드박스에서 직접 조사합니다.
  - Pi 백엔드는 Git 상태와 스테이징 및 비스테이징 diff를 프롬프트에 추가합니다.
    - UTF-8로 해석할 수 없는 바이트는 대체 문자로 표시합니다.
    - Pi는 파일 읽기 도구로 주변 코드와 추적되지 않는 파일을 확인할 수 있습니다.
  - `zc`는 반환된 Markdown을 그대로 출력합니다.

### 에이전트별로 구현하는 로직

- 각 백엔드는 공통 입력인 프롬프트와 모델 이름을 해당 에이전트의 호출 방식에 맞게 변환하고, 응답과 오류를 `anyhow::Result<String>`으로 반환합니다.
- 이 덕분에 명령 모듈에서는 에이전트별 실행 옵션이나 응답 형식을 처리할 필요가 없습니다.

- [Codex 백엔드](src/backends/codex.rs)는 메시지 생성에 `codex exec`, 리뷰에 `codex exec review`를 사용합니다.
  두 작업 모두 `--sandbox read-only`, `--ask-for-approval never`, `--ephemeral` 옵션으로 실행합니다.
  이 설정은 Codex 프로세스에 적용되며, 커밋 전 사용자 확인은 `zc`가 별도로 처리합니다.
- [Pi 백엔드](src/backends/pi.rs)는 `pi --print --no-session --no-extensions --no-mcp`로 실행하고 프롬프트를 표준 입력으로 전달합니다.
  커밋 메시지 생성에서는 `--no-tools`를 추가해 도구 사용을 막고,
  리뷰에서는 `--tools read,grep,find,ls`로 읽기 전용 조사만 허용합니다.

프롬프트는 표준 입력으로 전달합니다. 프로세스가 성공하면 표준 출력의 앞뒤 공백을 제거해 반환하고,
실패하면 종료 상태와 표준 오류를 함께 보고합니다.

### 새 백엔드 추가하기

1. [src/backends](src/backends)에 에이전트별 모듈을 만들고 `generate`와 `review`를 구현합니다.
   두 함수 모두 프롬프트와 선택적 모델을 받아 `anyhow::Result<String>`을 반환합니다.
2. [src/backends/mod.rs](src/backends/mod.rs)에 모듈과 `Backend` 열거형의 새 항목을 추가하고 두 메서드의 `match` 분기를 연결합니다.
   CLI는 `clap::ValueEnum`을 통해 새 항목을 `--backend`의 선택지로 인식합니다.
3. 기본 모델은 백엔드와 작업별로 선택합니다. 사용자가 지정한 `--model`을 우선하며,
   기본값이 없으면 에이전트 자체 설정을 사용합니다.
4. 테스트에서 프롬프트와 모델 전달, 리뷰의 읽기 전용 실행, 프로세스 실패 처리, 승인 전 커밋 방지를 확인합니다.

## macOS에서 sudo에 Touch ID 사용하기

`sudo` 인증에 Touch ID를 사용하려면 다음 명령을 실행하세요.

```sh
zc touch-id-for-sudo enable
```

끄려면 `zc touch-id-for-sudo disable`을 실행하세요. 설정을 변경할 때는 관리자 권한이 필요합니다.

Apple의 기본 템플릿을 기준으로 `/etc/pam.d/sudo_local`의 Touch ID 규칙을 변경하며, 사용자 정의 설정이 있으면 덮어쓰지 않고 중단합니다.

## Gradle wrapper 업데이트

`gradlew`가 실행 가능한 프로젝트 디렉터리에서 실행하세요.

```sh
zc gradle-wrapper
zc gradle-wrapper 8.14
```

`./gradlew :wrapper --gradle-version <버전>`과 `./gradlew :wrapper`를 순서대로 실행합니다.
버전을 생략하면 `latest`를 사용하고, 첫 번째 명령이 실패하면 두 번째 명령은 실행하지 않습니다.

## Homebrew 일괄 업데이트

> [!WARNING]
> 첫 단계인 `brew update-reset`은 Homebrew와 tap 저장소의 로컬 커밋과 커밋하지 않은 변경 사항을 삭제합니다. 보존할 작업이 있다면 실행 전에 별도로 백업하세요.

```sh
zc brew-upgrade-all
```

`brew`가 `PATH`에 있어야 합니다. 아래 명령을 순서대로 실행하며, 한 단계라도 실패하면 그 자리에서 중단합니다.

1. `brew update-reset`
2. `brew update`
3. `brew upgrade --greedy`
4. `brew autoremove`
5. `brew cleanup`
6. `brew doctor`
