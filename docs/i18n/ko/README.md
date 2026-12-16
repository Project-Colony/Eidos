<!-- eidos-i18n: source=README.md sha=38e5a9b2ca920843d915c64d86cd6b89d8719221 -->

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/brand/png/eidos-logo-1024.png">
  <img src="../../../assets/brand/png/eidos-logo-light-1024.png" alt="Eidos 로고: 막대가 끊긴 E와 그 옆의 속이 빈 마름모" width="280">
</picture>

# Eidos

Mod Organizer 2처럼 동작하고 게임 폴더에는 절대 쓰지 않는 네이티브
Linux 모드 매니저.

[![Latest release](https://img.shields.io/github/v/release/Project-Colony/Eidos?label=release&color=801f2c)](https://github.com/Project-Colony/Eidos/releases/latest)
[![CI](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-801f2c)](../../../LICENSE)
[![Platform: Linux](https://img.shields.io/badge/platform-linux-801f2c)](#설치)
[![Colony app: system](https://img.shields.io/badge/Colony-system-801f2c)](https://github.com/Project-Colony/Colony)

[설치](#설치) | [Steam 실행 옵션](#steam-실행-옵션) | [지원 게임](#지원-게임) | [문서](docs/README.md) | [번역](#번역) | [개인정보](#개인정보) | [릴리스](https://github.com/Project-Colony/Eidos/releases)

</div>

Linux에서 Mod Organizer 2는 Wine 위에서 돌아갑니다. Limo는 게임 폴더에 링크를 쓰고,
Fluorine-Manager는 시스템의 모든 프로그램이 볼 수 있는 모드 뷰를 마운트합니다. Eidos는
네이티브 프로그램이며, 실행할 때마다 모드의 병합 뷰를 만듭니다. 이 뷰는 게임의 프로세스만
볼 수 있는 마운트 네임스페이스 안의 FUSE 마운트입니다. 게임 폴더로 복사되는 것이 없으므로
크래시가 나도 정리할 것이 남지 않습니다. Eidos에는 Skyrim, Fallout, Oblivion, Morrowind,
Starfield, Enderal의 게임 정의가 있고, Stellar Blade, Stardew Valley, 7 Days to Die,
Crimson Desert의 정의도 있습니다.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/screenshots/main-window.png">
  <img src="../../../assets/screenshots/main-window-light.png" alt="Skyrim Special Edition 인스턴스를 연 Eidos 메인 창. 왼쪽: 우선순위 순서의 모드 목록이 Essentials, User Interface, Gameplay라는 이름의 색깔 구분자 아래에 묶여 있고, 맨 아래에 Overwrite 행이 있습니다. 오른쪽: 로드 순서, 각 플러그인의 모드 인덱스, Sort with LOOT 버튼이 있는 Plugins 탭." width="100%">
</picture>

> [!NOTE]
> 제작자는 SKSE, 스크립트 익스텐더 프리로더, Creation Club, LOOT로 정렬한 로드 순서,
> 프로필별 세이브와 함께 Skyrim SE를 매일 Eidos로 플레이합니다. 지금까지 실제 플레이로
> 검증된 게임군은 이것 하나입니다. Bethesda 게임 열 개와 다른 게임 네 개는 연결되어 있고
> 테스터가 필요합니다([지원 게임](#지원-게임) 참고). 그 게임들에서 얻은 결과는
> [이슈 트래커](https://github.com/Project-Colony/Eidos/issues)에 올려 주세요.

## Eidos를 쓰는 이유

- 병합 뷰는 게임의 프로세스 트리만 볼 수 있는 비공개 마운트 네임스페이스 안에 있습니다.
  다른 프로그램은, 두 번째 게임도 포함해서, 실제 게임 폴더를 봅니다. 게임이 종료되거나
  강제 종료되거나 기기의 전원이 끊기면 네임스페이스는 그 프로세스들과 함께 사라집니다.
- 프로필마다 `modlist.txt`, `plugins.txt`, `loadorder.txt`, INI, 세이브를 따로 가지며,
  모든 프로필이 `mods/` 폴더 하나를 함께 씁니다. 실행할 때 프로필의 플러그인 파일과 세이브
  폴더가 게임 자신의 경로 위에 bind-mount되므로, 프로필을 바꾸면 로드 순서와 세이브가 함께
  바뀝니다.
- Eidos는 setuid 도우미도 시스템 데몬도 설치하지 않으며, `sudo setcap`도
  `/etc/fuse.conf` 수정도 필요 없습니다. FUSE 데몬은 한 번의 실행 동안 사용자 권한으로
  돌다가 게임과 함께 끝납니다.
- Eidos는 실행 전마다 로드 순서의 스냅샷을 저장합니다. 크래시가 `plugins.txt`를 망가뜨리면
  Diagnostics 탭이 그것을 스냅샷과 비교하고, *Restore the pre-session order*가 옛 순서를
  되돌립니다. 게임이 모든 플러그인이 꺼진 `plugins.txt`를 남기면 Eidos는 프로필의 로드
  순서를 유지하고 그 이유를 보여 줍니다.
- *Test run*은 게임을 프로필의 모드로, 모드 없이, 또는 선택한 모드 중 켜진 것과 그
  마스터만으로 시작합니다. 그 실행의 세이브, INI 변경, 플러그인 상태, Overwrite 출력, 로그는
  `<instance>/test-run/`으로 가고, 게임이 끝나면 그룹마다 남길지 버릴지 고릅니다. Wine
  레지스트리처럼 그 밖의 곳에 쓰는 내용은 방향이 바뀌지 않습니다
  ([테스트 실행](docs/guide/usage.md#테스트-실행)).
- Eidos는 읽기 전용 레이어를 마운트할 때 한 번 인덱싱하므로, 파일 하나를 찾는 일은 모드
  폴더마다 확인하는 대신 해시 조회 한 번입니다. 평범하게 플레이한 실제 Skyrim SE
  인스턴스에서 세이브 로딩이 약 20초에서 6-7초로, 한 세션의 디렉터리 탐색이 560만 회에서
  33만 5천 회로 줄었습니다
  ([internals/performance.md](../../../docs/internals/performance.md), 영어).

### 비교

| | Eidos | Wine 위의 MO2 | Fluorine-Manager | Limo / 링크 배포기 |
|---|---|---|---|---|
| 매니저가 네이티브로 실행 | 예 | 아니요, Wine 안의 Windows 앱 | 예 (Qt 포팅) | 예 |
| 게임 폴더 무손상 | 예, 언제나 | 예 | 예 | 아니요, 그 안에 링크를 씀 |
| 병합 뷰가 보이는 대상 | 게임만 | 게임만 | 시스템 전체 | 해당 없음 |
| 크래시 후 정리 필요 | 없음 | 없음 | 죽은 마운트 복구 | 수동 해제 |
| root 모드 (ENB, 프리로더) | 예, 네이티브 | 플러그인 필요 | 플러그인 필요 | 부분적 |
| 필요한 권한 | 없음 | 없음 | `/etc/fuse.conf` 수정 | 없음 |

모든 Linux 방식을 담은 더 긴 표는
[project/landscape.md](../../../docs/project/landscape.md)(영어)에 있습니다.

## Mod Organizer 2처럼 동작

메인 창은 MO2의 두 칸 배치를 따릅니다. 왼쪽의 모드 목록은 우선순위 순서입니다. 목록에서
아래에 있는 모드가 그 위 모드들과의 파일 충돌에서 이깁니다. 맨 아래의 Overwrite 행은 그
모두를 이깁니다. 이 행에는 게임과 도구가 병합 뷰를 통해 쓰는 파일이 들어 있습니다. 오른쪽
칸에는 로드 순서가 있는 Plugins 탭과 Data, Conflicts, Overwrite, Archives, Saves, Downloads,
Diagnostics 탭이 있습니다. 프로필, 구분자, 카테고리, 첫 실행 마법사는 MO2와 같이
동작합니다.

Eidos는 MO2 자신의 파일을 읽고 쓰므로 MO2 구성이 그대로 넘어옵니다:

- CLF3나 Jackify로 설치한 Wabbajack 목록, 또는 다른 MO2 인스턴스는 휴대용 Eidos
  인스턴스로 열립니다. Eidos는 그 `mods/` 폴더, 각 `profiles/<name>/modlist.txt`, 플러그인
  목록을 읽고, `ModOrganizer.ini`는 그대로 유지합니다.
- Eidos는 모드의 `meta.ini`를 제자리에서 편집하고 바꾸지 않는 키는 바이트 하나까지 그대로
  두므로, MO2에서 온 버전, Nexus id, 카테고리, 추천 정보가 바뀌지 않고 돌아옵니다.
- 숨긴 파일에는 MO2의 `.mohidden` 접미사가 붙고, 카테고리 목록은 MO2의 `categories.dat`와
  `nexuscatmap.dat`이며, Nexus에서 받은 파일마다 옆에 MO2 형식의 `.meta` 파일이 생깁니다.
- 프로필 메뉴의 *Import from MO2*는 MO2 프로필의 모드 순서와 로드 순서를 가져옵니다
  (터미널에서는 `eidos import <game> <mo2-profile>`). Executables 대화 상자의
  *Import from ModOrganizer.ini*는 Wabbajack 목록이나 MO2 인스턴스의 도구를 추가합니다
  (`eidos tool <game> import-mo2 --write`). `eidos export`는 MO2의 CSV 형식으로 씁니다.

## 실행 과정, 단계별로

```mermaid
flowchart TB
    accTitle: Eidos를 통한 실행 과정
    accDescr: 스토어가 eidos-gui를 시작하고, eidos-gui는 eidos play를 실행합니다. eidos play는 비공개 마운트 네임스페이스를 만들고, 그 안에서 Overwrite, 모드, 게임 자신의 Data 폴더를 합친 FUSE 유니온을 게임의 Data 경로에 둡니다. 게임은 병합 뷰를 읽고, 게임이 쓰는 내용은 Overwrite에 들어갑니다. 다른 프로그램은 실제 게임 폴더만 보며, 그 폴더에는 아무것도 쓰지 않습니다.

    STORE["Steam, Heroic 또는 Legendary<br/>eidos-gui %command% 또는 래퍼"]
    GUI["eidos-gui<br/>창, 아무것도 마운트하지 않음"]
    CLI["eidos play<br/>마운트, 게임 실행, 마운트 해제"]

    subgraph NS["비공개 마운트 네임스페이스, 실행마다 하나"]
        subgraph STACK["Data 유니온, 높은 레이어부터"]
            OW["Overwrite<br/>쓰기 가능한 레이어"]
            MODS["켜진 모드<br/>우선순위 순, 맨 위가 이김"]
            BASE["게임 Data<br/>가장 낮은 레이어"]
        end
        VIEW["병합 뷰<br/>FUSE, 게임 자신의 Data 경로에"]
        GAME["Proton과 게임"]
    end

    DISK[("디스크의 게임 폴더<br/>쓰지 않음")]
    OTHER["다른 프로그램<br/>파일 관리자, 백업, 두 번째 게임"]

    STORE --> GUI
    GUI -->|Run| CLI
    CLI -->|생성| NS
    OW ~~~ MODS ~~~ BASE
    STACK --> VIEW
    VIEW -->|제공| GAME
    GAME -.->|새 파일과 바뀐 파일| OW
    DISK -.->|bind mount| BASE
    OTHER -->|이것만 봄| DISK

    classDef outside fill:#f2e9d0,stroke:#6e5a3e,color:#2b1d0e
    classDef eidos fill:#801f2c,stroke:#b87333,color:#f2e9d0
    classDef layer fill:#e6d9b6,stroke:#801f2c,color:#2b1d0e
    classDef write fill:#f0e0c8,stroke:#b87333,stroke-width:2px,color:#2b1d0e
    classDef disk fill:#e6d9b6,stroke:#2b1d0e,stroke-width:2px,color:#2b1d0e
    class STORE,OTHER,GAME outside
    class GUI,CLI,VIEW eidos
    class MODS,BASE layer
    class OW write
    class DISK disk
    style NS fill:transparent,stroke:#9c6b3c,stroke-width:2px,stroke-dasharray: 6 4
    style STACK fill:transparent,stroke:#9c6b3c
```

버건디색 상자는 Eidos의 구성 요소입니다. 구리색 테두리의 Overwrite가 유일하게 쓰기 가능한
레이어입니다.

1. 스토어가 게임의 명령과 함께 `eidos-gui`를 시작합니다. Steam은 게임의 실행 옵션을 통해,
   Heroic이나 Legendary는 게임의 래퍼로 지정된 Eidos를 통해 시작합니다. 아직 아무것도
   마운트되지 않았습니다.
2. *Run*이 `eidos play`를 시작하고, `eidos play`는 비공개 마운트 네임스페이스를 만듭니다.
3. 그 안에서 `eidos play`는 게임의 실제 Data 폴더를 가장 낮은 레이어로 인스턴스에
   bind-mount하고, 게임 자신의 Data 경로에 병합 뷰를 마운트합니다. 켜진 모드가 우선순위
   순서대로 Data 폴더 위에 놓이고, 유일하게 쓰기 가능한 레이어인 Overwrite가 맨 위에
   놓입니다.
4. 프로필의 세이브와 플러그인 파일이 게임의 경로 위에 bind-mount됩니다. root 모드가
   필요하면 두 번째 유니온이 게임 루트를 덮습니다.
5. Proton과 게임은 스토어가 넘긴 명령으로 네임스페이스 안에서 시작합니다. Eidos가 Proton으로
   게임을 직접 시작하는 일은 없습니다. 게임이 끝나면 네임스페이스와 그 마운트도 함께
   사라집니다.

설계와 FUSE를 쓰는 이유는
[internals/architecture.md](../../../docs/internals/architecture.md)(영어)에서 설명합니다.

## 하는 일

<table>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/conflicts-pane.png" width="100%" alt="Conflicts 탭: 충돌하는 모드 일곱 개와 각 모드가 이기는 충돌 파일 수, 이어서 선택한 모드 Skyrim 202X의 충돌 텍스처 파일 여덟 개가 각각 이김 또는 Cathedral Landscapes나 Majestic Mountains에 짐으로 표시되고, 아카이브 내부 파일 충돌 하나와 그 승자가 나옵니다"><br><sub>Conflicts: 충돌하는 파일마다 그 파일을 이기는 모드</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/executables-dialog.png" width="100%" alt="DynDOLOD를 선택한 Executables 대화 상자: 경로, 사전 요구 사항(Eidos에 포함된 DLL 세 개와 찾지 못한 .NET 10), Overwrite로 둔 Capture output into, 그리고 Pin to top, Hide from picker, Desktop shortcut 버튼"><br><sub>Executables: 도구의 사전 요구 사항과 출력이 가는 곳</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/data-pane.png" width="100%" alt="Data 탭: 병합된 Data 폴더를 트리로 보여 주며, 각 폴더와 파일을 제공하는 모드나 Overwrite, 그리고 행마다 Reveal, View, Hide 버튼이 있습니다"><br><sub>Data: 트리로 본 병합 뷰와 각 파일이 온 모드</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/diagnostics-pane.png" width="100%" alt="문제가 발견되지 않은 Diagnostics 탭: Freeze this version 버튼이 있는 게임 파일 카드, 창 크기, FUSE 패스스루, 레코드 한도를 확인할 수 없었던 플러그인 아홉 개, 마스터, Overwrite에 남은 생성 파일, Rebuild prefix 버튼이 있는 Proton 버전, 어떤 플러그인도 로드하지 않는 아카이브, 로드된 스크립트 익스텐더 플러그인 여덟 개의 카드"><br><sub>Diagnostics: 실행 전후에 확인하는 것</sub></td>
  </tr>
  <tr>
    <td colspan="2" valign="top"><img src="../../../assets/screenshots/fomod-installer-top.jpg" width="100%" alt="2단계 중 1단계의 FOMOD 설치 프로그램: 1K, 2K, 4K 텍스처 중 하나 선택, 선택적 추가 항목 두 개, 선택한 옵션의 미리 보기 이미지와 설명"><br><sub>선택지의 이미지와 설명을 보여 주는 FOMOD 설치 프로그램</sub></td>
  </tr>
</table>

### 모드와 플러그인

- Eidos는 단순 압축 파일, FOMOD 마법사, Wrye Bash BAIN 패키지, 지원하는 OBMM 스크립트가
  든 OMOD 컨테이너를 설치하고, 나머지는 수동 선택기로 설치합니다. FOMOD 모드를 다시
  설치하거나 업데이트하면 마법사가 지난 설치의 답으로 열립니다.
- Root 모드(스크립트 익스텐더 프리로더, ENB, Engine Fixes)는 Root Builder 플러그인 없이
  동작합니다.
- 로드 순서에는 LOOT 정렬이 내장되어 있고, 게임이 계산하는 방식 그대로의 모드 인덱스,
  마스터 누락 경고, 관리되지 않는 행으로 표시되는 DLC와 Creation Club 콘텐츠가 있습니다.
  LOOT가 dirty로 표시한 플러그인은 제자리가 아니라 xEdit의 QuickAutoClean으로 정리해
  `Cleaned plugins` 모드로 들어갑니다.
- Ctrl+Z와 Ctrl+Shift+Z는 모드 목록과 로드 순서의 변경을 되돌리고 다시 실행합니다. Skyrim과
  Fallout 4 세이브에서는, 프로필의 가장 최근 세이브 세 개 중 하나가 쓰는 모드를 끄거나
  제거할 때 먼저 묻고 플러그인 이름을 알려 줍니다.

모드 목록의 열, 필터, 마우스 제스처는 [usage.md](docs/guide/usage.md#모드-목록)에, 창의 각
탭은 [탭](docs/guide/usage.md#탭)에 나와 있습니다.

### 인스턴스와 프로필

- 인스턴스는 `~/.local/share/Colony/Eidos/instances/` 아래에 두는 전역이거나 휴대용입니다.
  휴대용은 원하는 곳 어디에나 두고 옮길 수 있는 자족적 폴더로, MO2의 휴대용 인스턴스와
  같습니다. 창, Steam 실행, 모든 CLI 명령은 마지막에 쓴 인스턴스를 쓰며, 모든 명령이 게임
  id 대신 인스턴스 폴더를 받습니다
  ([usage.md](docs/guide/usage.md#인스턴스-전역과-휴대용)).
- 세이브는 프로필에 속합니다. Skyrim과 Fallout 4 세이브에서는 Eidos가 각 세이브를 현재
  플러그인과 비교하고, 세이브가 필요로 하는 것을 켜는 버튼을 제공합니다. 매 세션 뒤에는
  가장 최근 세이브가 Steam Cloud를 위해 프리픽스로 다시 복사됩니다.
- 인스턴스는 게임 폴더의 사본에서 게임을 실행할 수 있습니다. Wabbajack 목록 자체의 사본,
  또는 *Freeze this version*이 만든 사본이며, 그러면 스토어 업데이트가 게임이 실행하는
  파일을 바꾸지 않습니다
  ([usage.md](docs/guide/usage.md#게임-파일-스토어-설치본-또는-사본)).
- 프로필은 게임과 도구 실행을 위한 실행 변수와 래퍼를 가질 수 있고, *Backups*는 프로필의
  모드 목록, 로드 순서, INI의 복원 지점을 보관합니다. `eidos sessions`는 기록된 실행을
  나열하고 하나를 현재 상태와 비교합니다.
- Eidos 1.18.4 이하는 파일을 `~/.config/eidos/`, `~/.local/share/eidos/`,
  `~/.local/state/`에 두었습니다. 그보다 새 버전을 처음 실행하면 그 파일들을
  [개인정보](#개인정보)에 나열된 Colony 폴더로 옮깁니다
  ([internals/paths.md](../../../docs/internals/paths.md#moving-off-the-old-layout), 영어).

### Nexus

- 브라우저에서 Nexus에 로그인하면 Eidos가 사이트의 Mod Manager Download 링크를 받고,
  업데이트를 확인하고, 제작자를 보여 줄 수 있습니다. `install.sh`가 대신 실행해 주는
  `eidos nxm --register`가 Eidos를 `nxm://` 처리기로 지정합니다.
- 업데이트는 제작자가 Nexus에 지정한 후속 파일 사슬을 따라가고, 모드 폴더를 새 파일로
  교체하며, 옛 폴더의 백업을 제안합니다. 모드는 우선순위와 활성화 여부를 유지하고, 설치할
  때 저장한 FOMOD 답이 재생됩니다.
- 컬렉션은 레시피에 따라 설치되며, 중단된 진행을 재개할 수 있고 Eidos가 지원하지 않는
  단계를 보고합니다. 무료 계정에서는 Eidos가 빠진 필수 파일의 Nexus 페이지를 차례로 열고,
  여러분이 페이지의 다운로드 버튼을 누릅니다
  ([usage.md](docs/guide/usage.md#nexus-컬렉션-설치하기)).
- *Offline mode*(Preferences, Nexus)는 Nexus 접근과 하루 한 번의 릴리스 확인을 멈춥니다.

### 도구

- xEdit, BodySlide, DynDOLOD 같은 모딩 도구는 게임의 Wine 프리픽스(Steam의 Proton
  프리픽스, 또는 Heroic이 만든 프리픽스) 안에서 병합 뷰를 통해 실행됩니다. 도구가 쓰는
  것은 Overwrite에 떨어지고, *Create mod...*가 그것을 새 모드로 옮깁니다.
- Skyrim SE에서 Eidos는 SSEEdit, SSEEdit QuickAutoClean, PGPatcher, Pandora, Nemesis,
  FNIS, BodySlide, DynDOLOD, TexGen, xLODGen, Synthesis, BethINI Pie를 게임 폴더 안, 모드
  안, 또는 게임들 옆에 두는 도구 폴더에서 찾아 주며, 각각 필요한 런타임과 함께입니다. 다른
  게임에는 자기 목록이 있습니다.
- 도구의 사전 요구 사항을 설치하기 전에는 아무것도 내려받지 않습니다. 릴리스 번들은
  Microsoft의 Visual C++ 2015-2022와 .NET 8 Desktop Runtime 설치 프로그램, 그리고 .NET 10
  런타임을 싣고 있습니다. 번들이 없으면 Eidos는 같은 파일을 Microsoft에서 내려받고 각각
  Eidos에 내장된 SHA-256과 대조합니다.

각 도구의 설정, 런타임, 출력은 [guide/tools.md](docs/guide/tools.md)에서 다룹니다.

### 진단

Diagnostics 탭은 마스터 누락, 어떤 플러그인도 로드하지 않는 아카이브, 모드 목록 어긋남,
손상된 로드 순서를 나열하고, 실행 뒤에는 스크립트 익스텐더의 로그가 로드되었다고 적은
플러그인을 나열합니다. 다른 카드는 스크립트 익스텐더가 게임 버전과 맞는지, 그리고 Steam
실행 옵션, Proton 버전, DLSS용 `PROTON_ENABLE_NVAPI`, `enblocal.ini`, `vm.max_map_count`,
지난 세션의 크래시 로그를 확인합니다. 모든 카드는
[troubleshooting.md](docs/guide/troubleshooting.md#health-카드)에 나와 있습니다.

*Find the mod behind a problem*은 용의 모드의 절반씩으로 테스트 실행을 되풀이하므로, 용의
모드가 200개면 약 8번의 실행이 듭니다
([usage.md](docs/guide/usage.md#문제를-일으키는-모드-찾기)).
`eidos check <instance> [--json]`은 창이 필요 없는 점검을 돌리며, 문제를 찾으면 1로
끝납니다. *Copy report*는 홈 폴더를 `~`로, 사용자 이름을 `<user>`로 적은 보고서를 복사하고,
Data 탭의 *Save tree*는 병합된 Data 트리를 각 파일의 출처와 함께 같은 방식으로 가려서
씁니다.

## 지원 게임

| 게임 | 상태 | 참고 |
|---|---|---|
| Skyrim Special Edition과 Anniversary Edition | 매일 플레이 | SKSE, 프리로더, Creation Club, LOOT |
| Fallout 4 | 끝에서 끝까지 연결됨, 테스터 필요 | F4SE 자동 교체, 아카이브 무효화, 별표 로드 순서, LOOT, `.fos` 세이브 ([guide/fallout4.md](docs/guide/fallout4.md)) |
| Skyrim LE, Skyrim VR, Enderal SE, Fallout 4 VR, Starfield | 연결됨, 테스터 필요 | |
| Fallout 3, Fallout NV, Oblivion, Morrowind | 연결됨, 테스터 필요 | 게임이 파일 날짜로 플러그인 순서를 정합니다. Eidos는 마운트 안에서만 날짜를 정하며, 프로필마다 순서가 하나입니다 |
| Stellar Blade | 연결됨, 테스터 필요 | `~mods`의 Unreal `.pak` 모드 |
| Stardew Valley | 연결됨, 테스터 필요 | SMAPI 모드, SMAPI는 따로 설치. Proton 위의 Windows 버전만 |
| 7 Days to Die | 연결됨, 테스터 필요 | 게임 옆의 `Mods/` 폴더 |
| Crimson Desert | 연결됨, 테스터 필요 | 코드 모드만(ASI, ReShade, `bin64`의 로더 DLL). PAZ 데이터 모드는 지원하지 않음 |

게임 하나는 TOML 파일 하나이고, 직접 만든 것은 다시 빌드하지 않고
`~/.config/Colony/Eidos/games/`에 넣을 수 있습니다
([internals/adding-games.md](../../../docs/internals/adding-games.md), 영어).

## 설치

필요한 것:

- x86_64 Linux. 릴리스 바이너리에는 glibc 2.39 이상이 필요합니다.
- FUSE 3: `PATH`에 있는 `fusermount3`, 그리고 사용자가 열 수 있는 `/dev/fuse`.
- 모드 압축 파일용 7-Zip 바이너리(`7z`, `7zz`, `7za` 중 하나).
- 스토어가 한 번 시작해서 Wine 프리픽스가 이미 있는 Proton 게임. Eidos는
  [지원 게임](#지원-게임)에 있는 모든 게임의 Steam 사본을 찾습니다. Skyrim SE의 GOG와 Epic
  사본, Fallout 3와 Fallout: New Vegas의 Epic 사본, Stardew Valley의 GOG 사본도 찾으며,
  이것들은 Heroic이나 Legendary로 실행됩니다.
- 비특권 사용자 네임스페이스. 커널 설정이 이를 막으면
  (`kernel.unprivileged_userns_clone=0`, `user.max_user_namespaces=0`, 또는 AppArmor의
  `kernel.apparmor_restrict_unprivileged_userns=1`) 실행 오류가 그 설정의 이름을 알려 주고,
  그것을 바꾸는 `sudo sysctl` 명령을 보여 줍니다.

그다음:

1. Colony에서 Eidos를 설치하거나,
   [최신 릴리스](https://github.com/Project-Colony/Eidos/releases/latest)에서
   `eidos-linux-bundle.tar.gz`를 내려받아 풀고 `./install.sh`를 실행합니다
   ([바이너리 직접 내려받기](#바이너리-직접-내려받기) 참고).
2. Steam에서 게임을 오른쪽 클릭하고 속성을 연 다음, 실행 옵션을 Eidos의 절대 경로와 그 뒤의
   `%command%`로 설정합니다. 아래 표에 경로가 있습니다.
3. 플레이를 누릅니다. Eidos가 그 게임의 인스턴스로 열립니다. 모드를 설치하고 LOOT로 정렬한
   다음, *Run*을 눌러 병합 뷰를 통해 게임을 시작합니다.

| 설치 방식 | 실행 옵션 또는 래퍼 | 안내서 |
|---|---|---|
| Colony | `~/.local/share/Colony/apps/Eidos/eidos-linux %command%` | [Colony를 통해](docs/guide/install.md#colony를-통해) |
| 릴리스 번들 | `~/.local/bin/eidos-gui %command%`, `./install.sh --system` 뒤에는 `/usr/local/bin/eidos-gui %command%` | [릴리스 번들](docs/guide/install.md#릴리스-번들) |
| Arch 패키지 | `/usr/bin/eidos-gui %command%` | [Arch](docs/guide/install.md#arch) |
| `just install`로 한 소스 빌드 | `~/.local/bin/eidos-gui %command%` | [소스에서 빌드](docs/guide/install.md#소스에서-빌드) |
| Heroic, 위의 GOG와 Epic 사본용 | Heroic의 게임 설정에 래퍼를 추가하고, 실행 파일로 `eidos-gui`(또는 `eidos-linux`)의 절대 경로를 넣고 인수는 비워 둡니다 | [게임 실행하기](docs/guide/usage.md#게임-실행하기) |
| Legendary 단독 | `~/.config/legendary/config.ini`의 게임 `[<app>]` 섹션이나 `[default]` 아래에 `wrapper =`와 `eidos-gui`(또는 `eidos-linux`)의 절대 경로 | [게임 실행하기](docs/guide/usage.md#게임-실행하기) |

### Colony를 통해 (권장)

[Colony](https://github.com/Project-Colony/Colony)에서 Eidos를 검색해 설치하세요.
업데이트는 런처를 통해 들어옵니다. Colony는 파일 하나, `eidos-linux`를 설치합니다. 창이면서,
`eidos`라는 이름의 링크를 통해 호출하면 `eidos` 명령줄이기도 합니다. 이 파일에는 릴리스
번들에 있는 NIF 모델 미리 보기 도우미도, Microsoft 런타임도 들어 있지 않습니다. 도우미가
없으면 미리 보기 칸에 안내가 나오고 나머지는 모두 동작하며, 도구의 사전 요구 사항을
설치하면 Eidos가 Microsoft에서 런타임을 내려받습니다. `eidos` 링크와 Nexus 다운로드
처리기는 [install.md](docs/guide/install.md#colony를-통해)에서 설명합니다.

### Arch Linux

Eidos는 AUR에 없습니다. 이 저장소를 클론한 곳에서 PKGBUILD가 현재 `main`을 `eidos-git`
패키지로 빌드합니다:

```bash
cd packaging && makepkg -si
```

이 패키지는 `eidos`, `eidos-gui`, `eidos-nif-preview`, `eidos-fuse`, `eidos-launch`를
`/usr/bin`에 설치하고, 시스템 전체 `nxm://` 처리기, 데스크톱 항목, 아이콘도 함께 설치하며,
`fuse3`, `7zip`, `xdg-utils`에 의존합니다. `runtimes/` 폴더는 싣지 않으므로 도구가 필요로
할 때 Microsoft 런타임을 내려받습니다. 업데이트하려면 `makepkg -si`를 다시 실행하세요.

### 바이너리 직접 내려받기

[최신 릴리스](https://github.com/Project-Colony/Eidos/releases/latest)에서
파일 하나를 받으세요:

| 파일 | 무엇인가 |
|---|---|
| `eidos-linux` | Colony가 설치하는 것과 같은, 파일 하나로 된 프로그램 전체 |
| `eidos-linux-bundle.tar.gz` | `eidos`, `eidos-gui`, NIF 미리 보기 도우미, Visual C++ 2015-2022와 .NET 8 Desktop Runtime 설치 프로그램, .NET 10 런타임, 아이콘, 라이선스 고지, 그리고 데스크톱 항목과 Nexus 다운로드 처리기를 등록하는 설치 프로그램 |

먼저 [코드 서명 정책](#코드-서명-정책)에 나온 대로 내려받은 파일을 확인한 다음:

```bash
tar xzf eidos-linux-bundle.tar.gz
cd eidos-linux-bundle
./install.sh
```

설치 프로그램은 sudo 없이 바이너리를 `~/.local/bin`에 넣고, 번들의 `runtimes/`를
`~/.local/share/Colony/Eidos/runtimes`로 복사합니다. 옵션(`--system`, `--bindir DIR`,
`--from DIR`, 그리고 실험적인 FUSE 패스스루를 위한 `--cap`)은
[install.md](docs/guide/install.md#릴리스-번들)에 있습니다.

Eidos는 스스로 업데이트하지 않습니다. 업데이트하려면 새 번들의 `install.sh`를 실행하세요
(다른 방법은 [업데이트](docs/guide/install.md#업데이트)에 있습니다). 더 새로운 릴리스가
나오면 메뉴 모음의 Help 뒤에 그 릴리스 노트로 가는 링크가 나타납니다. Eidos가 언제
확인하는지는 [개인정보](#개인정보)의 릴리스 확인 행에 나와 있습니다.

### 소스에서 빌드

```bash
git clone https://github.com/Project-Colony/Eidos && cd Eidos
just build
just install
```

Rust 1.100 이상이 필요하고, NIF 미리 보기 도우미를 위해 `just`, CMake 3.20 이상, C++17
컴파일러도 필요합니다. `just build`는 코드 생성 단위 하나와 fat LTO를 쓰는 릴리스 프로필을
사용하며, `just profile=dev build`는 더 빨리 컴파일됩니다. 빌드 시간, 바이너리 크기,
`just` 없이 쓰는 명령은 [install.md](docs/guide/install.md#소스에서-빌드)에 있습니다.

### Steam 실행 옵션

Eidos는 게임의 실행 명령으로 동작하며, 그래서 게임이 시작되기 전에 마운트할 수 있습니다.
대부분의 구성에는 이 한 줄이면 충분합니다:

```
~/.local/bin/eidos-gui %command%
```

> [!IMPORTANT]
> Steam은 `PATH`를 읽지 않습니다. [설치](#설치)의 표에 나온 대로 설치 위치의 절대 경로를
> 쓰세요. Colony로 설치했다면 그 경로는 `~/.local/share/Colony/apps/Eidos/eidos-linux`입니다.

플레이를 누르지 않고 Eidos를 직접 열면, *Run*은 게임을 스토어에 넘깁니다.
`steam -applaunch <appid>`를 실행하거나, `heroic://launch` 링크를 열거나,
`legendary launch <app>`를 실행합니다. 그러면 스토어가 실행 옵션이나 래퍼를 적용해 Eidos를
다시 시작하고, 그 창에서 *Run*을 누르게 됩니다. 스토어 설정이 없으면 *Run*은 아무것도
시작하지 않고 어떤 설정을 추가할지 보여 줍니다.
*Start the game at once when a store opens Eidos*(Preferences, 기본값은 꺼짐)를 켜면,
Eidos는 Diagnostics 점검을 돌리고 확인할 것이 없을 때 창을 보이지 않은 채 게임을
시작합니다.

환경 변수는 그 줄 앞에 붙입니다. 여러 개를 함께 쓸 수 있습니다.

| 원하는 것 | 줄 앞에 붙일 것 |
|---|---|
| Community Shaders와 함께 쓰는 DLSS | `PROTON_ENABLE_NVAPI=1`. 이것이 없으면 DLSS가 시작되지 않고 오류도 나오지 않습니다. 전체 점검 목록은 [guide/graphics.md](docs/guide/graphics.md)에 있습니다 |
| 화면에 FPS 카운터 | `DXVK_HUD=fps` |
| 모드 없는 드라이버 수준 프레임 보간 (RTX 40/50) | `NVPRESENT_ENABLE_SMOOTH_MOTION=1`. Community Shaders 자체의 프레임 생성과는 절대 함께 쓰지 마세요 |
| 버그 신고용 상세 로그 | `EIDOS_LOG=debug` (세션 로그는 `~/.local/share/Colony/Eidos/logs/`에 떨어집니다) |
| 이번 실행을 휴대용 인스턴스 하나에 고정 | `EIDOS_INSTANCE=/path/to/folder`. 이것이 없으면 Eidos는 마지막에 쓴 인스턴스를 엽니다 |
| *Start the game at once*가 켜져 있을 때 한 번만 창 보기 | `EIDOS_WINDOW=1` |

Community Shaders에 DLSS와 프레임 생성을 쓰면 그 줄은 다음과 같습니다:

```
PROTON_ENABLE_NVAPI=1 ~/.local/bin/eidos-gui %command%
```

같은 변수를 프로필의 실행 변수에 넣을 수도 있으며, 그러면 프로필별로 유지되고 도구
실행에도 적용됩니다 ([usage.md](docs/guide/usage.md#프로필별-변수와-래퍼)). 마운트의
디버깅 스위치(`EIDOS_FUSE_STATS`, `EIDOS_FUSE_THREADS`, `EIDOS_FUSE_TRACE`, 캐시와 인덱스
이분 탐색 토글)는 [troubleshooting.md](docs/guide/troubleshooting.md#vfs-진단하기)에 있고,
`EIDOS_FUSE_PASSTHROUGH`는
[패스스루가 기본으로 꺼져 있는 이유](docs/guide/troubleshooting.md#패스스루가-기본으로-꺼져-있는-이유)에서
다룹니다.

## 문서

모든 것은 [docs/](docs/)에 있고, [docs/README.md](docs/README.md)에서 읽는 사람을 기준으로
정리되어 있습니다. 대부분의 사람에게 필요한 페이지:

| 문서 | 다루는 내용 |
|---|---|
| [guide/install.md](docs/guide/install.md) | Eidos를 기기에 설치하고 Steam이 그것을 가리키게 하기 |
| [guide/usage.md](docs/guide/usage.md) | CLI와 GUI, 처음부터 끝까지 |
| [guide/tools.md](docs/guide/tools.md) | xEdit, BodySlide, DynDOLOD: 추가하는 법, 그리고 도구 이름에 따라 고르는 런타임 |
| [guide/fallout4.md](docs/guide/fallout4.md) | Fallout 4: 실행 우회 수단이 필요 없는 이유, 버전 브랜치, NVIDIA 무기 잔해 크래시 |
| [guide/graphics.md](docs/guide/graphics.md) | Community Shaders, DLSS, 프레임 생성: 실행 옵션, 그리고 오류 없이 이것들을 멈추게 하는 설정 |
| [guide/troubleshooting.md](docs/guide/troubleshooting.md) | 무언가 이상해 보일 때: 스위치, 카운터, 알려진 문제 |

보안 정책과 취약점 신고 방법은 [SECURITY.md](../../../SECURITY.md)(영어)에 있습니다.

## 번역

플레이어에게 필요한 페이지는 15개 언어로 번역되어 있습니다. 영어가 정본입니다. 번역이
영어와 어긋나면, 영어 파일이 맞습니다.

[Français](../fr/README.md) | [Русский](../ru/README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | [Português (BR)](../pt-BR/README.md) | [简体中文](../zh-CN/README.md) | [Polski](../pl/README.md) | [Italiano](../it/README.md) | [Українська](../uk/README.md) | [日本語](../ja/README.md) | [繁體中文](../zh-TW/README.md) | [Čeština](../cs/README.md) | [한국어](README.md) | [Türkçe](../tr/README.md) | [Nederlands](../nl/README.md)

나머지는 영어입니다: `docs/internals/`, `docs/project/`, `CHANGELOG.md`, `SECURITY.md`.
번역마다 그것이 만들어진 영어 파일의 해시를 담고 있으며, 오래된 번역을 고쳐 쓰고 해시를
다시 찍기 전까지 CI가 실패합니다
([internals/contributing.md](../../../docs/internals/contributing.md#build-and-test), 영어).

## 코드 서명 정책

모든 릴리스 파일은 개발자 기기가 아니라 CI에서 Project Colony 조직이 서명합니다.
릴리스 페이지에서 각 파일 옆에 있는 것:

| 파일 | 무엇인가 |
|---|---|
| `<asset>.sig` | 조직의 릴리스 키로 만든, 파일에 대한 ed25519 서명 |
| `<asset>.meta` | 파일을 그 파일 이름, sha256, 릴리스 버전에 묶는 세 줄 |
| `<asset>.meta.sig` | `.meta`에 대한 ed25519 서명 |

개인 키는 조직의 비밀 값이며, 아무것도 빌드하지 않는 작업 안에서 공용
[sign-and-publish 워크플로](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/.github/workflows/sign-and-publish.yml)만
사용합니다. Eidos를 컴파일하는 작업은 그것을 절대 보지 못합니다.
Colony는 Eidos를 설치하거나 업데이트하기 전에 세 파일을 모두 확인하고, 설치된
것보다 오래된 릴리스는 거부합니다. OpenSSL 3으로 내려받은 파일을 직접 확인하려면
(모든 파일에 같은 명령이 통합니다):

```bash
cat > colony-release.pub <<'EOF'
-----BEGIN PUBLIC KEY-----
MCowBQYDK2VwAyEARNjg3Nn8H6/aBg1unwGjkUTcrdTxERNefVaqU8cFu0s=
-----END PUBLIC KEY-----
EOF
a=eidos-linux
openssl pkeyutl -verify -pubin -inkey colony-release.pub -rawin -in "$a" -sigfile "$a.sig"
openssl pkeyutl -verify -pubin -inkey colony-release.pub -rawin -in "$a.meta" -sigfile "$a.meta.sig"
cat "$a.meta"     # version=<tag>, asset=<file name>, sha256=<digest>
sha256sum "$a"    # the digest must equal the sha256 line
```

릴리스를 빌드하고 서명하고 게시하는 방법:
[design/releases.md](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/design/releases.md#5-signing)(영어).

## 개인정보

Eidos는 원격 측정도, 분석 데이터도, 크래시 보고도 보내지 않습니다. 이 표에 있는
서버 말고는 어디에도 연결하지 않으며, 그것도 거기 적힌 동작을 할 때만입니다.
Offline 모드(Preferences, Nexus)는 Nexus로 가는 모든 연결과 하루 한 번의 릴리스 확인을
멈춥니다.

| 데이터 | 저장 또는 전송 | 어디에, 그리고 왜 |
|---|---|---|
| 환경 설정, 인스턴스 목록, 게임 정의, 확장 매니페스트 | 저장 | `~/.config/Colony/Eidos/` |
| 인스턴스, 도구 런타임, 세션 로그 | 저장 | `~/.local/share/Colony/Eidos/`, 또는 휴대용 인스턴스에 고른 폴더 |
| LOOT 마스터리스트 | 저장 | `~/.cache/Colony/Eidos/loot/` |
| 릴리스 확인 | 전송 | 시작할 때 하루 한 번까지, `api.github.com/repos/Project-Colony/Eidos/releases/latest`로 요청 한 번. Eidos는 릴리스 태그만 읽고 아무것도 내려받지 않습니다. 기본으로 켜져 있고 Preferences에서 끌 수 있으며, Offline 모드에서는 건너뛰고, `/usr/local`이 아닌 `/usr` 아래에 설치된 사본은 패키지 관리자가 업데이트하므로 건너뜁니다. [GitHub 개인정보 처리방침](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Nexus 로그인 | 전송 | 로그인하면 브라우저에서 `users.nexusmods.com`이 열리고, 그 결과는 Eidos가 그 로그인 동안만 `127.0.0.1`에 여는 수신기로 돌아옵니다. 그다음 Eidos는 `users.nexusmods.com/oauth/token`에서 그것을 토큰으로 바꾸고, Nexus가 토큰 서명에 쓰는 공개 키를 가져옵니다. [Nexus Mods 개인정보 처리방침](https://help.nexusmods.com/article/20-privacy-policy) |
| Nexus 자격 증명 | 저장 | 액세스 토큰과 갱신 토큰, `~/.config/Colony/Eidos/nexus.ini`에 모드 0600으로. 예전 Eidos가 거기 쓴 `api_key=` 줄은 남겨 두지만 절대 읽지 않습니다. 지워도 됩니다. |
| Nexus 요청 | 전송 | Nexus 기능을 쓸 때 `api.nexusmods.com`으로: 계정 이름과 프리미엄 여부, 모드와 파일 정보, 업데이트 확인, 컬렉션, 다운로드 링크. 추천과 추적 중인 모드는 업데이트를 확인할 때마다 읽고, Endorse나 Track을 누르면 씁니다. 모드 요구 사항, 설명, 변경 내역, 컬렉션 검색은 `api.nexusmods.com/v2/graphql`로 갑니다. 모든 요청에는 액세스 토큰이 실리고 Eidos와 그 버전이 명시됩니다. |
| Nexus 다운로드 | 전송 | 요청한 파일을, 다운로드 링크가 가리키는 Nexus CDN 호스트에서 받아 인스턴스의 다운로드 폴더에 저장하고, 각 파일 옆에 MO2 형식의 `.meta`를 둡니다. |
| `nxm://` 링크 | 저장 | `install.sh`가 대신 실행해 주는 `eidos nxm --register`가 `~/.local/share/applications/eidos-nxm.desktop`을 쓰고 `xdg-mime`으로 그것을 `nxm://` 처리기로 지정하므로, 사이트의 Mod Manager Download 버튼이 링크를 Eidos에 넘깁니다. Arch 패키지는 같은 항목을 시스템 전체에 설치합니다. |
| LOOT 마스터리스트 | 전송 | 게임의 첫 LOOT 정렬 때와 업데이트를 요청할 때마다 `raw.githubusercontent.com/loot/...`에서. 여러분의 것은 아무것도 보내지 않습니다. [GitHub 개인정보 처리방침](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| 도구 런타임 | 전송 | 도구의 사전 요구 사항을 설치할 때만, 그리고 릴리스 번들에 없던 것만(단일 `eidos-linux` 파일과 소스 빌드에는 아무것도 없습니다): `builds.dotnet.microsoft.com`의 .NET 10 런타임과 `download.visualstudio.microsoft.com`의 Visual C++ 및 .NET 8 설치 프로그램(각각 Eidos에 내장된 SHA-256과 일치하지 않으면 거부), 항상 `builds.dotnet.microsoft.com`에서 받고 같은 방식으로 확인하는 .NET 10 SDK, 그리고 나머지 사전 요구 사항(.NET Framework 4.8, XACT, .NET 6과 7)을 위한 `winetricks`로, 설치할 것을 Microsoft와 winetricks가 쓰는 다른 호스트에서 내려받습니다. [Microsoft 개인정보 처리방침](https://www.microsoft.com/en-us/privacy/privacystatement) |
| 세션 로그 | 저장 | `~/.local/share/Colony/Eidos/logs/`, 모드 0600: 인스턴스당 세션 열 개, 30일 뒤 정리. 홈 폴더는 `~`로, 사용자 이름은 `<user>`로 적히므로 로그를 그대로 이슈에 붙여 넣을 수 있습니다. 여러분이 보내지 않는 한 기기를 떠나지 않습니다. |
| 실행 기록 | 저장 | `<instance>/logs/sessions/`: 게임이나 도구 실행마다 프로필, 활성화된 모드와 그 버전 및 Nexus 파일 id, 플러그인 순서, 프로필 INI별 체크섬, 게임과 Eidos 버전, 종료 코드, 그 실행에서 만들어진 세이브. 최신 50개를 보관하며 `eidos sessions`가 읽고 `eidos pack`은 포함하지 않습니다. 기기를 떠나지 않습니다. |
| 업데이트 보고서 | 저장 | `<instance>/logs/updates/<mod>.json`: 마지막 업데이트나 Replace가 그 모드 폴더에서 바꾼 것. `eidos pack`은 포함하지 않습니다. |
| 바로가기 | 저장 | `install.sh`가 `eidos.desktop`과 아이콘을 `~/.local/share` 아래에 씁니다. 여러분이 만든 도구나 프로필 바로가기는 `~/.local/share/applications`로 갑니다. |
| 데스크톱 알림 | 해당 없음 | 기본값은 꺼짐. 켜면 D-Bus(`org.freedesktop.Notifications`)로 데스크톱의 알림 서비스에 가고, 끝난 작업의 이름을 담습니다. |
| 여러분이 여는 링크 | 해당 없음 | 모드 페이지와 그 밖의 링크는 `xdg-open`을 통해 여러분의 브라우저에서 열립니다. |
| 확장 | 해당 없음 | 설치한 [확장](docs/guide/extensions.md)은 여러분의 기기에서 별도 프로그램으로 실행됩니다. 확장이 하는 일은 이 표에서 다루지 않습니다. |

## 라이선스

Eidos의 원본 코드는 GPL-3.0-or-later입니다. [LICENSE](../../../LICENSE)를
참고하세요. 다음 부분은 "or later" 선택지가 없는 GPL-3.0입니다:

- `eidos-install`의 OMOD 스크립트 이식 코드.
  [원저자 표기](../../../crates/eidos-install/src/install/omod/known_handlers/UPSTREAM.md)를 참고하세요;
- 내장된 nifly 라이브러리 위에 만든 `eidos-nif-preview` 도우미.
  [구성 요소의 라이선스와 저작자 표기](../../../crates/eidos-nif-preview/UPSTREAM.md)를 참고하세요;
- 로드 순서 코드가 링크하는 `esplugin`과 `libloadorder` crate. 이들은
  `GPL-3.0`을 선언합니다.

바이너리에 들어 있는 다른 Rust crate는 각자의 라이선스(MIT, Apache-2.0, BSD
등)를 유지합니다. 릴리스 번들은 `licenses/crates/`에 그 고지문과 함께 모든
crate와 그 라이선스의 목록을 담고 있습니다.

바이너리에는 Microsoft가 직접 배포하는 DirectX 재배포 DLL 여덟 개(`d3dcompiler_47`,
`d3dcompiler_43`, `d3dx9_43`, `d3dx11_43`, 32비트와 64비트)도 들어 있으며, gzip으로
압축해 저장합니다(17.9 MB 대신 7.9 MB). 모드나 도구가 필요로 할 때 Eidos가 이것들을 게임의
프리픽스에 풀어 둡니다. 이것들은 Microsoft의 재배포 조건을 따릅니다.
[출처](../../../crates/eidos-gamefeatures/assets/PROVENANCE.md)를 참고하세요.

릴리스 번들은 `runtimes/` 아래에 Microsoft의 Visual C++ 2015-2022 설치 프로그램, .NET 8
Desktop Runtime 설치 프로그램, .NET 10 런타임 zip도 Microsoft가 배포한 그대로 싣고
있습니다. 그 조건은 `licenses/microsoft-runtimes/`(`vc_redist.txt`, `dotnet.txt`)에
있습니다.

### 감사의 말

- [ModOrganizer2](https://github.com/ModOrganizer2/modorganizer)와
  [usvfs](https://github.com/ModOrganizer2/usvfs): Eidos는 이들의 동작을 따르며, Eidos의
  MO2 호환성은 이들의 소스와 대조해 확인했습니다
- [LOOT](https://loot.github.io/): libloot을 통한 정렬 엔진
- [Fluorine-Manager](https://github.com/SulfurNitride/Fluorine-Manager),
  [Limo](https://github.com/limo-app/limo), 그리고 다른 Linux 매니저들:
  [project/landscape.md](../../../docs/project/landscape.md)(영어)가 Eidos를 각각과
  비교합니다
