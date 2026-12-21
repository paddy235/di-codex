# di-codex

[简体中文](README.md) · [English](README.en.md) · [日本語](README.ja.md) · **한국어** · [繁體中文](README.zh-TW.md)

버전 변경 이력은 **[CHANGELOG.md](CHANGELOG.md)** 참고.

디아블로 이모탈 **도감 + 허수아비 훈련장** 데스크톱 앱 — Rust + egui 네이티브 GUI, 단일 실행 파일, 오프라인 동작, 런타임 의존성 없음.

## 기능

**도감**: 세트 / 전설 장비 / 전설 보석 / 펫 / 룬 / 직업을 로컬에서 열람·검색.

**허수아비 훈련장**: 피해 시뮬레이션 엔진. 모든 입력은 클라이언트 실측 데이터(`hero.db`의 `hero_stat` 테이블, `monster_level_rate_trial` 몬스터 기준값)에서 오며, 수식의 각 계수에는 출처를 표기합니다 — `[실측]` 클라이언트 실제 필드, `[유도]` 알려진 필드의 조합, `[가정]` 게임이 공개하지 않은 조정 가능한 기본값. `[가정]` 값은 UI에 표시되므로 시뮬레이션 결과를 게임 내 정확한 값으로 오인하지 않습니다.

## 빌드

Rust 툴체인이 필요하며 타깃은 `x86_64-pc-windows-gnu`(CRT 정적 링크, VC++ 런타임 불필요)입니다.

```powershell
cargo build --release
```

산출물은 `target/release/di-codex.exe`이며 어떤 Windows 머신에든 복사해 실행할 수 있습니다.

### C 컴파일러(rusqlite `bundled` 요구)

`bundled` 기능은 SQLite C 소스를 컴파일하므로 C 컴파일러가 필요합니다. 둘 중 하나를 선택하세요:

| 방법 | 절차 |
|---|---|
| **zig** (권장, 설치 불필요) | [zig](https://ziglang.org/download/)를 받아 `zig.exe`를 PATH에 두거나 `ZIG_PATH`로 지정 |
| **MinGW-w64** | MSYS2 / MinGW를 설치하고 `gcc.exe`를 PATH에 추가 |

`.\tools\build.ps1`은 `ZIG_PATH` → PATH → 일반 경로 순으로 컴파일러를 찾고,
`tools/gccshim.rs`로 `gcc.exe` 전달 심을 생성합니다. cc-rs가 항상
`--target=x86_64-pc-windows-gnu`를 넘기는데 zig cc는 `pc` 세그먼트를 받지 않기 때문입니다.

```powershell
.\tools\build.ps1              # release
.\tools\build.ps1 -Debug       # 콘솔 창 포함(로그 확인용)
.\tools\build.ps1 -Clean       # 먼저 정리
```

빌드 산출물은 `dist/`(`dist/di-codex.exe` + `dist/data/`)에 모이며, 압축을 풀면 바로 실행됩니다.

### Rust 환경이 없을 때

```powershell
.\tools\bootstrap-rust.ps1
```

관리자 권한 없이 포터블 MinGW-w64 + rustup을 받아옵니다(중국 내수는 칭화 미러 사용).
기본 위치는 `%LOCALAPPDATA%\rust-bootstrap`이며 `RUST_BOOTSTRAP_DIR`로 변경할 수 있습니다.
프록시가 필요하면 `HTTPS_PROXY=socks5h://127.0.0.1:1080`을 설정하세요.

## 디렉터리

| 경로 | 설명 |
|---|---|
| `src/main.rs` | 진입점, 창 생성 |
| `src/data/` | 도감 데이터 로딩 및 시드 데이터 |
| `src/sim/` | 허수아비 피해 시뮬레이션 엔진 |
| `src/ui/` | egui UI: 테마, 폰트, 위젯, 훈련장 |
| `proto/` | UI 프로토타입(HTML 미리보기 + 레이아웃 이미지) |
| `tools/` | 빌드·툴체인 스크립트 |

## 데이터

첫 실행 시 실행 파일과 같은 위치에 `data/codex.db`(SQLite)를 생성해
"복사만 하면 실행"이라는 그린 버전 약속을 지킵니다. 데이터베이스와 빌드 산출물은 버전 관리에 포함하지 않습니다.

## 라이선스

MIT

## 후원

이 프로젝트가 도움이 되었다면 자발적인 후원을 환영합니다 → **[SPONSOR.md](SPONSOR.md)**

## 관련 저장소

| 저장소 | 설명 |
|---|---|
| [di-re](https://gitee.com/paddy235/di-re) | 클라이언트 프로토콜 리버싱, 캐릭터 데이터 추출, 라운드별 증거(비공개) |
| [di-immortal-codex](https://gitee.com/paddy235/di-immortal-codex) | 데이터 서비스(Go, 비공개) |
