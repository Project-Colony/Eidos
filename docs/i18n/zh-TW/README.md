<!-- eidos-i18n: source=README.md sha=38e5a9b2ca920843d915c64d86cd6b89d8719221 -->

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/brand/png/eidos-logo-1024.png">
  <img src="../../../assets/brand/png/eidos-logo-light-1024.png" alt="Eidos 標誌:一個橫槓斷開的 E,旁邊是一個空心菱形" width="280">
</picture>

# Eidos

原生 Linux 模組管理器,用起來像 Mod Organizer 2,
從不寫入你的遊戲資料夾。

[![Latest release](https://img.shields.io/github/v/release/Project-Colony/Eidos?label=release&color=801f2c)](https://github.com/Project-Colony/Eidos/releases/latest)
[![CI](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-801f2c)](../../../LICENSE)
[![Platform: Linux](https://img.shields.io/badge/platform-linux-801f2c)](#安裝)
[![Colony app: system](https://img.shields.io/badge/Colony-system-801f2c)](https://github.com/Project-Colony/Colony)

[安裝](#安裝) | [Steam 啟動選項](#steam-啟動選項) | [支援的遊戲](#支援的遊戲) | [文件](docs/README.md) | [翻譯](#翻譯) | [隱私](#隱私) | [發行版](https://github.com/Project-Colony/Eidos/releases)

</div>

在 Linux 上,Mod Organizer 2 在 Wine 裡執行。Limo 會把連結寫進遊戲資料夾,
Fluorine-Manager 則掛載一份系統上每個程式都看得到的模組檢視。Eidos 是原生程式,
每次啟動時為你的模組建立一份合併檢視:一個位於掛載命名空間內、只有遊戲的行程看得到的
FUSE 掛載。沒有東西被複製進遊戲資料夾,所以當機之後沒有東西需要清理。Eidos 有
Skyrim、Fallout、Oblivion、Morrowind、Starfield 和 Enderal 的遊戲定義,也有
Stellar Blade、Stardew Valley、7 Days to Die 和 Crimson Desert 的定義。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/screenshots/main-window.png">
  <img src="../../../assets/screenshots/main-window-light.png" alt="Eidos 主視窗,開啟的是一個 Skyrim Special Edition 實例。左邊:依優先順序排列的模組清單,分在名為 Essentials、User Interface 和 Gameplay 的彩色分隔線底下,最下方是 Overwrite 列。右邊:Plugins 分頁,顯示載入順序、每個外掛的模組索引和一個 Sort with LOOT 按鈕。" width="100%">
</picture>

> [!NOTE]
> 作者每天都透過 Eidos 玩 Skyrim SE,有 SKSE、script extender 預載器、Creation Club、
> LOOT 排序過的載入順序和各設定檔獨立的存檔。目前只有這一個遊戲家族在實際遊玩中得到
> 驗證。另外十款 Bethesda 遊戲和四款其他遊戲已經接好線,需要測試者
> (見[支援的遊戲](#支援的遊戲))。這些遊戲的測試結果請回報到
> [issue 追蹤器](https://github.com/Project-Colony/Eidos/issues)。

## 為什麼是 Eidos

- 合併檢視位於一個私有的掛載命名空間裡,只有遊戲的行程樹看得到它。其他程式,
  包括第二款遊戲,看到的是真正的遊戲資料夾。遊戲結束或被殺掉,或機器斷電時,
  命名空間會隨它的行程一起消失。
- 每個設定檔擁有自己的 `modlist.txt`、`plugins.txt`、`loadorder.txt`、INI 與存檔,
  所有設定檔共用同一個 `mods/` 資料夾。啟動時,設定檔的外掛檔案與存檔資料夾會
  bind-mount 蓋在遊戲自己的路徑之上,所以切換設定檔會同時切換載入順序與存檔。
- Eidos 不安裝 setuid 輔助程式或系統常駐程式,不需要 `sudo setcap`,也不用改
  `/etc/fuse.conf`。FUSE 常駐程式以你的使用者身分為一次啟動執行,並隨遊戲結束。
- 每次執行之前,Eidos 都會儲存一份載入順序的快照。如果一次當機弄壞了 `plugins.txt`,
  Diagnostics 分頁會把它和快照比對,*Restore the pre-session order* 會把舊的順序放回去。
  如果遊戲留下一個所有外掛都被關閉的 `plugins.txt`,Eidos 會保留設定檔的載入順序,
  並說明原因。
- *Test run* 會用設定檔的模組、不帶模組,或只帶選取且已啟用的模組及其 master 來啟動遊戲。
  那次執行的存檔、INI 變更、外掛狀態、Overwrite 輸出與日誌都進入 `<instance>/test-run/`,
  遊戲結束時你逐組決定保留或丟棄。這些以外的寫入(例如寫到 Wine 登錄檔)不會被重新導向
  ([測試執行](docs/guide/usage.md#測試執行))。
- Eidos 在掛載時為唯讀的各層建一次索引,所以找一個檔案只是一次雜湊查詢,而不是在每個
  模組資料夾裡檢查一遍。在一個正常遊玩的真實 Skyrim SE 實例上,這讓載入存檔從約 20 秒
  降到 6 或 7 秒,一次工作階段的目錄掃描從 560 萬次降到 33.5 萬次
  ([internals/performance.md](../../../docs/internals/performance.md),英文)。

### 它和其他方案的比較

| | Eidos | 透過 Wine 的 MO2 | Fluorine-Manager | Limo / 連結式部署器 |
|---|---|---|---|---|
| 管理器原生執行 | 是 | 否,Wine 裡的 Windows 程式 | 是(Qt 移植) | 是 |
| 遊戲目錄不受動 | 是,永遠 | 是 | 是 | 否,連結被寫進去 |
| 合併檢視對誰可見 | 只有遊戲 | 只有遊戲 | 整個系統 | 不適用 |
| 當機後需要清理 | 沒有 | 沒有 | 陳舊掛載的復原 | 手動取消部署 |
| root 模組(ENB、預載器) | 是,原生 | 需要外掛程式 | 需要外掛程式 | 部分 |
| 需要的特權 | 沒有 | 沒有 | 改 `/etc/fuse.conf` | 沒有 |

[project/landscape.md](../../../docs/project/landscape.md)(英文)有一張涵蓋所有 Linux
做法的更長的表。

## 用起來像 Mod Organizer 2

主視窗採用 MO2 的雙欄版面。左邊的模組清單依優先順序排列:清單中位置較低的模組,在檔案
衝突中勝過它上面的模組。最下方的 Overwrite 列勝過所有模組,它存放遊戲與你的工具透過
合併檢視寫入的檔案。右欄有顯示載入順序的 Plugins 分頁,以及 Data、Conflicts、Overwrite、
Archives、Saves、Downloads 和 Diagnostics 分頁。設定檔、分隔線、類別和首次啟動精靈的用法
與 MO2 相同。

Eidos 讀寫 MO2 自己的檔案,所以 MO2 的設定可以直接沿用:

- 用 CLF3 或 Jackify 安裝的 Wabbajack 清單,或另一個 MO2 實例,會以可攜 Eidos 實例的身分
  開啟。Eidos 讀取它的 `mods/` 資料夾、每個 `profiles/<name>/modlist.txt` 與外掛清單,
  並保留它的 `ModOrganizer.ini`。
- Eidos 就地編輯模組的 `meta.ini`,沒改動的每個鍵都逐位元組保留,所以來自 MO2 的版本、
  Nexus id、類別與推薦狀態原樣保留。
- 隱藏的檔案帶 MO2 的 `.mohidden` 後綴,類別目錄就是 MO2 的 `categories.dat` 與
  `nexuscatmap.dat`,每個 Nexus 下載旁邊都有一個 MO2 格式的 `.meta` 檔案。
- 設定檔選單裡的 *Import from MO2* 會接手一個 MO2 設定檔的模組順序與載入順序
  (終端機裡是 `eidos import <game> <mo2-profile>`)。Executables 對話框裡的
  *Import from ModOrganizer.ini* 會加入 Wabbajack 清單或 MO2 實例的工具
  (`eidos tool <game> import-mo2 --write`)。`eidos export` 會寫出 MO2 的 CSV 格式。

## 一次啟動的每一步

```mermaid
flowchart TB
    accTitle: 透過 Eidos 啟動遊戲的過程
    accDescr: 商店啟動 eidos-gui,eidos-gui 執行 eidos play。eidos play 建立一個私有掛載命名空間,並在遊戲的 Data 路徑上放置一個 FUSE 聯集,由 Overwrite、模組與遊戲自己的 Data 資料夾組成。遊戲讀取合併檢視,它的寫入落進 Overwrite。其他程式只看到真正的遊戲資料夾,而這個資料夾從不被寫入。

    STORE["Steam、Heroic 或 Legendary<br/>eidos-gui %command% 或包裝器"]
    GUI["eidos-gui<br/>視窗,不掛載任何東西"]
    CLI["eidos play<br/>掛載、執行遊戲、卸載"]

    subgraph NS["私有掛載命名空間,每次啟動一個"]
        subgraph STACK["Data 聯集,最高層在前"]
            OW["Overwrite<br/>可寫入的層"]
            MODS["已啟用的模組<br/>依優先順序,最上面的勝出"]
            BASE["遊戲 Data<br/>最低層"]
        end
        VIEW["合併檢視<br/>FUSE,位於遊戲自己的 Data 路徑"]
        GAME["Proton 與遊戲"]
    end

    DISK[("磁碟上的遊戲資料夾<br/>從不寫入")]
    OTHER["其他程式<br/>檔案管理員、備份、第二款遊戲"]

    STORE --> GUI
    GUI -->|Run| CLI
    CLI -->|建立| NS
    OW ~~~ MODS ~~~ BASE
    STACK --> VIEW
    VIEW -->|提供給| GAME
    GAME -.->|新增與變更的檔案| OW
    DISK -.->|bind mount| BASE
    OTHER -->|只看到| DISK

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

酒紅色的方框是 Eidos 的組成部分。帶銅色邊框的 Overwrite 是唯一可寫入的層。

1. 商店帶著遊戲的命令啟動 `eidos-gui`:Steam 透過遊戲的啟動選項,Heroic 或 Legendary
   透過被設為遊戲包裝器的 Eidos。此時還沒有掛載任何東西。
2. *Run* 啟動 `eidos play`,它會建立一個私有掛載命名空間。
3. 在命名空間裡,`eidos play` 把遊戲真正的 Data 資料夾當作最低層 bind-mount 進實例,
   並在遊戲自己的 Data 路徑上掛載合併檢視:已啟用的模組依優先順序位於 Data 資料夾之上,
   Overwrite 在最上面,是唯一可寫入的層。
4. 設定檔的存檔與外掛檔案會 bind-mount 蓋在遊戲的路徑之上。需要 root 模組時,第二個
   聯集會覆蓋遊戲根目錄。
5. Proton 與遊戲在命名空間裡,依商店傳來的命令啟動。Eidos 從不自己用 Proton 啟動遊戲。
   遊戲結束時,命名空間及其掛載會一起消失。

[internals/architecture.md](../../../docs/internals/architecture.md)(英文)說明了設計,
以及為什麼使用 FUSE。

## 它做些什麼

<table>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/conflicts-pane.png" width="100%" alt="Conflicts 分頁:七個互相衝突的模組,以及每個模組贏下的爭用檔案數;接著是所選模組 Skyrim 202X 的八個爭用貼圖檔案,每個都標明它勝出,或輸給 Cathedral Landscapes 或 Majestic Mountains;還有一個封裝檔內部檔案衝突及其勝出者"><br><sub>Conflicts:每個爭用檔案,以及贏下它的模組</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/executables-dialog.png" width="100%" alt="選取 DynDOLOD 的 Executables 對話框:它的路徑,它的前置需求(三個隨 Eidos 附帶的 DLL,以及找不到的 .NET 10),維持在 Overwrite 的 Capture output into,以及 Pin to top、Hide from picker 和 Desktop shortcut 按鈕"><br><sub>Executables:工具的前置需求,以及它的輸出去向</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/data-pane.png" width="100%" alt="Data 分頁:以樹狀顯示合併後的 Data 資料夾,標出提供每個資料夾與檔案的模組或 Overwrite,每一列都有 Reveal、View 和 Hide 按鈕"><br><sub>Data:以樹狀顯示的合併檢視,以及每個檔案來自哪個模組</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/diagnostics-pane.png" width="100%" alt="沒有發現問題的 Diagnostics 分頁:卡片依序是帶 Freeze this version 按鈕的遊戲檔案、視窗大小、FUSE passthrough、九個無法檢查紀錄上限的外掛、master、留在 Overwrite 裡的產生檔案、帶 Rebuild prefix 按鈕的 Proton 版本、一個沒有外掛載入的封裝檔,以及已載入的八個 script extender 外掛"><br><sub>Diagnostics:執行前後檢查的項目</sub></td>
  </tr>
  <tr>
    <td colspan="2" valign="top"><img src="../../../assets/screenshots/fomod-installer-top.jpg" width="100%" alt="位於 2 步中第 1 步的 FOMOD 安裝程式:在 1K、2K 或 4K 貼圖之間選擇,兩個選用的附加項目,所選選項的預覽圖與說明"><br><sub>FOMOD 安裝程式,附選項的圖片與說明</sub></td>
  </tr>
</table>

### 模組與外掛

- Eidos 安裝單純的壓縮檔、FOMOD 精靈、Wrye Bash BAIN 套件、帶有受支援 OBMM 腳本的 OMOD
  容器,其餘的則靠手動選擇器。重新安裝或更新 FOMOD 模組時,精靈會以上次安裝的答案開啟。
- Root 模組(script extender 預載器、ENB、Engine Fixes)不需要 Root Builder 外掛程式就能
  運作。
- 載入順序內建 LOOT 排序、和遊戲自己算出來一樣的模組索引、缺少 master 的警告,以及以未受
  管理的列顯示的 DLC 與 Creation Club 內容。被 LOOT 標記為 dirty 的外掛,由 xEdit 的
  QuickAutoClean 清理進一個 `Cleaned plugins` 模組,絕不就地修改。
- Ctrl+Z 和 Ctrl+Shift+Z 復原和重做對模組清單與載入順序的變更。對於 Skyrim 和 Fallout 4
  的存檔,停用或移除一個被設定檔最新三個存檔之一用到的模組時,會先詢問並指出那些外掛。

模組清單的欄位、篩選器與滑鼠手勢見 [usage.md](docs/guide/usage.md#模組清單),
視窗的每個分頁見[分頁](docs/guide/usage.md#分頁)。

### 實例與設定檔

- 實例是全域的,放在 `~/.local/share/Colony/Eidos/instances/` 底下,或是可攜的:
  一個可以放在任何地方、隨意移動的自我完備資料夾,和 MO2 的可攜實例一樣。視窗、Steam
  啟動與每一個 CLI 命令都使用你上次用的那一個,而且每個命令都接受實例資料夾來代替遊戲 id
  ([usage.md](docs/guide/usage.md#實例全域與可攜))。
- 存檔屬於設定檔。對於 Skyrim 和 Fallout 4 的存檔,Eidos 會把每份存檔和你目前的外掛比對,
  並提供一個按鈕啟用存檔需要的東西。每次工作階段之後,最新的存檔會被複製回前綴,
  給 Steam Cloud 用。
- 實例可以從遊戲資料夾的副本執行遊戲:Wabbajack 清單自己的副本,或
  *Freeze this version* 做出的副本,這樣商店更新不會改變遊戲所執行的檔案
  ([usage.md](docs/guide/usage.md#遊戲檔案商店安裝還是副本))。
- 設定檔可以為它的遊戲與工具執行帶上啟動變數與包裝器,*Backups* 保留它的模組清單、
  載入順序與 INI 的還原點。`eidos sessions` 列出已記錄的執行,並把其中一次與目前狀態比較。
- Eidos 1.18.4 及更舊的版本把檔案放在 `~/.config/eidos/`、`~/.local/share/eidos/` 與
  `~/.local/state/`。較新版本第一次啟動時,會把它們搬到[隱私](#隱私)底下列出的 Colony
  資料夾([internals/paths.md](../../../docs/internals/paths.md#moving-off-the-old-layout),英文)。

### Nexus

- 在瀏覽器中登入 Nexus 後,Eidos 可以接收網站的 Mod Manager Download 連結、檢查更新,
  並顯示作者。`eidos nxm --register`(`install.sh` 會替你執行)會把 Eidos 設為 `nxm://`
  處理器。
- 更新會沿著作者在 Nexus 上設定的後繼鏈,用新檔案取代模組的資料夾,並提供舊資料夾的備份。
  模組保留它的優先順序與啟用狀態,安裝時儲存的 FOMOD 答案會被重播。
- 合集會按照配方安裝,進度可以中斷後繼續,並回報 Eidos 不支援的步驟。在免費帳號上,
  Eidos 會依序開啟每個缺少的必要檔案的 Nexus 頁面,由你按下頁面上的下載按鈕
  ([usage.md](docs/guide/usage.md#安裝一份-nexus-合集))。
- *Offline mode*(Preferences, Nexus)會停止存取 Nexus,以及每天一次的版本檢查。

### 工具

- xEdit、BodySlide、DynDOLOD 與同類的模組工具,是穿過合併檢視、在遊戲的 Wine 前綴
  (Steam 的 Proton 前綴,或 Heroic 設好的前綴)裡執行的。它們寫入的內容落進 Overwrite,
  *Create mod...* 會把它移進一個新模組。
- 對於 Skyrim SE,Eidos 會在遊戲資料夾、某個模組裡,或你擺在遊戲旁邊的工具資料夾裡,
  找到 SSEEdit、SSEEdit QuickAutoClean、PGPatcher、Pandora、Nemesis、FNIS、BodySlide、
  DynDOLOD、TexGen、xLODGen、Synthesis 和 BethINI Pie,每一個都帶著它需要的執行階段。
  其他遊戲有各自的清單。
- 在你安裝某個工具的前置需求之前,不會下載任何東西。發行套件附帶 Microsoft 的
  Visual C++ 2015-2022 和 .NET 8 Desktop Runtime 安裝程式,以及 .NET 10 執行階段。
  沒有套件時,Eidos 會從 Microsoft 下載同樣的檔案,每個都對照編進 Eidos 的 SHA-256 檢查。

[guide/tools.md](docs/guide/tools.md) 說明每個工具的設定、執行階段與輸出。

### 診斷

Diagnostics 分頁列出缺少的 master、沒有外掛載入的封裝檔、模組清單偏移、損壞的載入順序,
以及在一次執行之後,script extender 的日誌列為已載入的外掛。其他卡片會檢查 script
extender 是否符合遊戲版本,以及 Steam 啟動選項、Proton 版本、DLSS 需要的
`PROTON_ENABLE_NVAPI`、`enblocal.ini`、`vm.max_map_count` 和上次工作階段的當機日誌;
所有卡片列在 [troubleshooting.md](docs/guide/troubleshooting.md#health-卡片)。

*Find the mod behind a problem* 每次用一半的嫌疑模組重複測試執行,所以 200 個嫌疑對象
大約要 8 次執行([usage.md](docs/guide/usage.md#找出造成問題的模組))。
`eidos check <instance> [--json]` 執行不需要視窗的檢查,發現問題時以 1 結束。
*Copy report* 會複製一份把你的家目錄寫成 `~`、使用者名稱寫成 `<user>` 的報告,
Data 分頁上的 *Save tree* 則寫出合併後的 Data 樹,附上每個檔案的來源,以同樣方式遮蔽。

## 支援的遊戲

| 遊戲 | 狀態 | 說明 |
|---|---|---|
| Skyrim Special Edition 與 Anniversary Edition | 每天遊玩 | SKSE、預載器、Creation Club、LOOT |
| Fallout 4 | 整條線已接好,需要測試者 | 自動換上 F4SE、封裝檔失效、星號載入順序、LOOT、`.fos` 存檔([guide/fallout4.md](docs/guide/fallout4.md)) |
| Skyrim LE、Skyrim VR、Enderal SE、Fallout 4 VR、Starfield | 已接好線,需要測試者 | |
| Fallout 3、Fallout NV、Oblivion、Morrowind | 已接好線,需要測試者 | 遊戲依檔案日期排列外掛;Eidos 只在掛載內設定這些日期,每個設定檔一份順序 |
| Stellar Blade | 已接好線,需要測試者 | `~mods` 裡的 Unreal `.pak` 模組 |
| Stardew Valley | 已接好線,需要測試者 | SMAPI 模組,SMAPI 需另外安裝;僅限在 Proton 下執行的 Windows 版 |
| 7 Days to Die | 已接好線,需要測試者 | 遊戲旁邊的 `Mods/` 資料夾 |
| Crimson Desert | 已接好線,需要測試者 | 只有程式碼模組(ASI、ReShade、`bin64` 裡的載入器 DLL);不支援 PAZ 資料模組 |

一款遊戲就是一個 TOML 檔案,你自己的可以放進 `~/.config/Colony/Eidos/games/`,不必重新
建置([internals/adding-games.md](../../../docs/internals/adding-games.md),英文)。

## 安裝

你需要:

- x86_64 Linux。發行版的執行檔需要 glibc 2.39 或更新版本。
- FUSE 3:`PATH` 裡的 `fusermount3`,以及你的使用者能開啟的 `/dev/fuse`。
- 用來處理模組壓縮檔的 7-Zip 執行檔(`7z`、`7zz` 或 `7za`)。
- 一款已由商店啟動過一次、因此已有 Wine 前綴的 Proton 遊戲。Eidos 會偵測
  [支援的遊戲](#支援的遊戲)裡每款遊戲的 Steam 副本。它也會偵測 Skyrim SE 的 GOG 與 Epic
  副本、Fallout 3 與 Fallout: New Vegas 的 Epic 副本,以及 Stardew Valley 的 GOG 副本,
  這些透過 Heroic 或 Legendary 執行。
- 非特權使用者命名空間。當某個核心設定擋住它們時(`kernel.unprivileged_userns_clone=0`、
  `user.max_user_namespaces=0`,或 AppArmor 的 `kernel.apparmor_restrict_unprivileged_userns=1`),
  啟動錯誤會指出這個設定,並給出修改它的 `sudo sysctl` 命令。

接著:

1. 從 Colony 安裝 Eidos,或從[最新發行版](https://github.com/Project-Colony/Eidos/releases/latest)
   下載 `eidos-linux-bundle.tar.gz`,解開後執行 `./install.sh`
   (見[直接下載執行檔](#直接下載執行檔))。
2. 在 Steam 裡對遊戲按右鍵,開啟內容,把啟動選項設為 Eidos 的絕對路徑加上 `%command%`,
   如下表所示。
3. 按下 Play。Eidos 會在該遊戲的實例上開啟。安裝模組,用 LOOT 排序,然後按 *Run*
   讓遊戲穿過合併檢視啟動。

| 安裝方式 | 啟動選項或包裝器 | 指南 |
|---|---|---|
| Colony | `~/.local/share/Colony/apps/Eidos/eidos-linux %command%` | [透過 Colony](docs/guide/install.md#透過-colony) |
| 發行套件 | `~/.local/bin/eidos-gui %command%`,用 `./install.sh --system` 安裝後則是 `/usr/local/bin/eidos-gui %command%` | [發行套件](docs/guide/install.md#發行套件) |
| Arch 套件 | `/usr/bin/eidos-gui %command%` | [Arch](docs/guide/install.md#arch) |
| 用 `just install` 從原始碼建置 | `~/.local/bin/eidos-gui %command%` | [從原始碼建置](docs/guide/install.md#從原始碼建置) |
| Heroic,用於上面的 GOG 與 Epic 副本 | 在 Heroic 裡該遊戲的設定中加入一個包裝器,執行檔填 `eidos-gui`(或 `eidos-linux`)的絕對路徑,不帶引數 | [啟動遊戲](docs/guide/usage.md#啟動遊戲) |
| 單獨使用 Legendary | 在 `~/.config/legendary/config.ini` 裡該遊戲的 `[<app>]` 區段或 `[default]` 區段下,寫 `wrapper =` 加上 `eidos-gui`(或 `eidos-linux`)的絕對路徑 | [啟動遊戲](docs/guide/usage.md#啟動遊戲) |

### 透過 Colony(推薦)

在 [Colony](https://github.com/Project-Colony/Colony) 裡搜尋 Eidos 並安裝。
更新會透過啟動器送達。Colony 只安裝一個檔案 `eidos-linux`:它是視窗,而透過名為
`eidos` 的連結呼叫時,它也是 `eidos` 命令列。這個檔案既不帶發行套件裡的 NIF 模型預覽
輔助程式,也不帶其中的 Microsoft 執行階段。少了輔助程式,預覽窗格會顯示一則提示,其他
一切照常運作;而當你安裝工具的前置需求時,Eidos 會從 Microsoft 下載執行階段。
[install.md](docs/guide/install.md#透過-colony) 說明了 `eidos` 連結與 Nexus 下載處理器。

### Arch Linux

Eidos 不在 AUR 上。在這個儲存庫的複本裡,PKGBUILD 會把目前的 `main` 建置成 `eidos-git`
套件:

```bash
cd packaging && makepkg -si
```

它會把 `eidos`、`eidos-gui`、`eidos-nif-preview`、`eidos-fuse` 和 `eidos-launch` 安裝到
`/usr/bin`,附帶一個全系統的 `nxm://` 處理器、一個桌面項目與圖示,並依賴 `fuse3`、
`7zip` 和 `xdg-utils`。它不附 `runtimes/` 資料夾,所以工具需要 Microsoft 執行階段時才會
下載。要更新,再執行一次 `makepkg -si`。

### 直接下載執行檔

從[最新發行版](https://github.com/Project-Colony/Eidos/releases/latest)取得一個檔案:

| 檔案 | 它是什麼 |
|---|---|
| `eidos-linux` | 整個程式合為一個檔案,和 Colony 安裝的一樣 |
| `eidos-linux-bundle.tar.gz` | `eidos`、`eidos-gui`、NIF 預覽輔助程式、Visual C++ 2015-2022 和 .NET 8 Desktop Runtime 安裝程式、.NET 10 執行階段、圖示、授權聲明,以及一個會註冊桌面項目與 Nexus 下載處理器的安裝程式 |

先依照[程式碼簽章政策](#程式碼簽章政策)驗證下載的檔案,然後:

```bash
tar xzf eidos-linux-bundle.tar.gz
cd eidos-linux-bundle
./install.sh
```

安裝程式不需要 sudo,會把執行檔放進 `~/.local/bin`,並把套件的 `runtimes/` 複製到
`~/.local/share/Colony/Eidos/runtimes`。它的選項(`--system`、`--bindir DIR`、
`--from DIR`,以及用於實驗性 FUSE passthrough 的 `--cap`)見
[install.md](docs/guide/install.md#發行套件)。

Eidos 不會自己更新。要更新,執行新套件的 `install.sh`(其他途徑見
[更新](docs/guide/install.md#更新))。有更新的發行版時,選單列的 Help 之後會出現指向其
發行說明的連結;Eidos 何時檢查,見[隱私](#隱私)底下的版本檢查那一列。

### 從原始碼建置

```bash
git clone https://github.com/Project-Colony/Eidos && cd Eidos
just build
just install
```

需要 Rust 1.100 或更新版本,另加 `just`、CMake 3.20 或更新版本,以及供 NIF 預覽輔助程式
使用的 C++17 編譯器。`just build` 使用 release 設定檔,即一個 codegen unit 和 fat LTO,
`just profile=dev build` 編譯得比較快。[install.md](docs/guide/install.md#從原始碼建置)
列出建置時間、執行檔大小,以及不用 `just` 的命令。

### Steam 啟動選項

Eidos 是作為遊戲的啟動命令執行的,這正是它能在遊戲啟動前完成掛載的原因。大多數設定只需要
這一行:

```
~/.local/bin/eidos-gui %command%
```

> [!IMPORTANT]
> Steam 不會讀取你的 `PATH`。請寫上你安裝位置的絕對路徑,也就是[安裝](#安裝)底下的表格
> 所列的路徑。透過 Colony 安裝時,它是 `~/.local/share/Colony/apps/Eidos/eidos-linux`。

如果你不按 Play,而是自己開啟 Eidos,*Run* 會把遊戲交給它的商店:執行
`steam -applaunch <appid>`、開啟一個 `heroic://launch` 連結,或執行
`legendary launch <app>`。接著商店套用啟動選項或包裝器,再次啟動 Eidos,你在那個視窗裡
按 *Run*。商店的設定缺少時,*Run* 什麼也不啟動,並顯示要加入哪項設定。開啟
*Start the game at once when a store opens Eidos*(Preferences,預設關閉)後,Eidos 會執行
Diagnostics 檢查,並在沒有任何需要注意的事時,不顯示視窗就啟動遊戲。

環境變數放在這一行前面,可以組合使用。

| 你想要 | 放在這一行前面 |
|---|---|
| 搭配 Community Shaders 的 DLSS | `PROTON_ENABLE_NVAPI=1`。沒有它,DLSS 不會啟動,也不會出現任何錯誤;完整檢查清單在 [guide/graphics.md](docs/guide/graphics.md) |
| 畫面上的 FPS 計數器 | `DXVK_HUD=fps` |
| 驅動層級的影格插補,零模組(RTX 40/50) | `NVPRESENT_ENABLE_SMOOTH_MOTION=1`,絕不要和 Community Shaders 自己的影格生成一起用 |
| 給錯誤回報用的詳細日誌 | `EIDOS_LOG=debug`(工作階段日誌落在 `~/.local/share/Colony/Eidos/logs/`) |
| 把這次啟動釘在某個可攜實例上 | `EIDOS_INSTANCE=/path/to/folder`。沒有它,Eidos 會開啟你上次用的實例 |
| 在 *Start the game at once* 開啟時,為某一次啟動顯示視窗 | `EIDOS_WINDOW=1` |

對於搭配 DLSS 與影格生成的 Community Shaders,這一行會變成:

```
PROTON_ENABLE_NVAPI=1 ~/.local/bin/eidos-gui %command%
```

同樣的變數也可以放進設定檔的啟動變數,這樣它們按設定檔保存,也會套用到工具執行
([usage.md](docs/guide/usage.md#每個設定檔的變數與包裝器))。掛載的除錯開關
(`EIDOS_FUSE_STATS`、`EIDOS_FUSE_THREADS`、`EIDOS_FUSE_TRACE`,以及快取與索引的二分排查
開關)見 [troubleshooting.md](docs/guide/troubleshooting.md#診斷-vfs),
[為什麼 passthrough 預設關閉](docs/guide/troubleshooting.md#為什麼-passthrough-預設關閉)
說明 `EIDOS_FUSE_PASSTHROUGH`。

## 文件

一切都在 [docs/](../../) 裡,並在 [docs/README.md](docs/README.md) 依讀者分類索引。
大多數人需要的頁面:

| 文件 | 內容 |
|---|---|
| [guide/install.md](docs/guide/install.md) | 把 Eidos 裝到你的機器上,並讓 Steam 指向它 |
| [guide/usage.md](docs/guide/usage.md) | CLI 與 GUI,從頭到尾 |
| [guide/tools.md](docs/guide/tools.md) | xEdit、BodySlide、DynDOLOD:如何加入,以及依工具名稱選用的執行階段 |
| [guide/fallout4.md](docs/guide/fallout4.md) | Fallout 4:為什麼它不需要啟動上的變通做法、各版本分支、NVIDIA 武器碎片當機 |
| [guide/graphics.md](docs/guide/graphics.md) | Community Shaders、DLSS 與影格生成:啟動選項,以及會讓它們不報錯就停止運作的設定 |
| [guide/troubleshooting.md](docs/guide/troubleshooting.md) | 看起來不對勁時:開關、計數器、已知問題 |

[SECURITY.md](../../../SECURITY.md)(英文)有安全政策以及如何回報漏洞。

## 翻譯

玩家需要的頁面已翻譯成 15 種語言。英文是準的:當翻譯和它有出入時,以英文檔案為準。

[Français](../fr/README.md) | [Русский](../ru/README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | [Português (BR)](../pt-BR/README.md) | [简体中文](../zh-CN/README.md) | [Polski](../pl/README.md) | [Italiano](../it/README.md) | [Українська](../uk/README.md) | [日本語](../ja/README.md) | [繁體中文](README.md) | [Čeština](../cs/README.md) | [한국어](../ko/README.md) | [Türkçe](../tr/README.md) | [Nederlands](../nl/README.md)

其餘的一切是英文:`docs/internals/`、`docs/project/`、`CHANGELOG.md` 與 `SECURITY.md`。
每一份翻譯都帶著它所依據的英文檔案的雜湊值,過期的翻譯在更新並重新蓋章之前,CI 會一直
失敗([internals/contributing.md](../../../docs/internals/contributing.md#build-and-test),英文)。

## 程式碼簽章政策

每一個發行檔案都由 Project Colony 組織在 CI 中簽章,從不在開發者的機器上簽。在發行
頁面上,每個檔案旁邊都有:

| 檔案 | 它是什麼 |
|---|---|
| `<asset>.sig` | 以組織的發行金鑰對該檔案做的 ed25519 簽章 |
| `<asset>.meta` | 三行內容,把該檔案綁定到它的檔名、它的 sha256 與發行版本 |
| `<asset>.meta.sig` | 對 `.meta` 做的 ed25519 簽章 |

私鑰是組織的機密,只由共用的
[sign-and-publish 工作流程](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/.github/workflows/sign-and-publish.yml)
在一個不建置任何東西的 job 中使用;編譯 Eidos 的那些 job 從來看不到它。
Colony 在安裝或更新 Eidos 之前會檢查這三個檔案,並拒絕比已安裝版本更舊的發行版。
要用 OpenSSL 3 自己驗證下載的檔案(同樣的命令適用於每一個檔案):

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

發行版如何建置、簽章與發布:
[design/releases.md](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/design/releases.md#5-signing)(英文)。

## 隱私

Eidos 不傳送任何遙測、分析資料或當機報告。除了這張表裡列出的伺服器之外,它不連線到
任何伺服器,而且只在表中所寫的動作時才連線。Offline mode(Preferences, Nexus)會停止
所有與 Nexus 的連線,以及每天一次的版本檢查。

| 資料 | 儲存或傳送 | 在哪裡,以及為什麼 |
|---|---|---|
| 偏好設定、實例清單、遊戲定義與擴充清單 | 儲存 | `~/.config/Colony/Eidos/` |
| 實例、工具執行階段、工作階段日誌 | 儲存 | `~/.local/share/Colony/Eidos/`,或你為可攜實例選擇的資料夾 |
| LOOT 主清單 | 儲存 | `~/.cache/Colony/Eidos/loot/` |
| 版本檢查 | 傳送 | 啟動時,每天最多一次,對 `api.github.com/repos/Project-Colony/Eidos/releases/latest` 發出一個請求。Eidos 只讀發行標籤,不下載任何東西。它預設開啟,可在 Preferences 關閉,在 Offline mode 以及安裝在 `/usr` 底下、`/usr/local` 之外(由套件管理員更新)的副本上會略過。[GitHub 隱私權聲明](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Nexus 登入 | 傳送 | 登入時會在你的瀏覽器開啟 `users.nexusmods.com`,它會把結果交回給 Eidos 只為這次登入在 `127.0.0.1` 上開啟的監聽程式。接著 Eidos 在 `users.nexusmods.com/oauth/token` 把它換成權杖,並取得 Nexus 用來簽署權杖的公開金鑰。[Nexus Mods 隱私權政策](https://help.nexusmods.com/article/20-privacy-policy) |
| Nexus 憑證 | 儲存 | 存取權杖與更新權杖,存放在 `~/.config/Colony/Eidos/nexus.ini`,權限模式 0600。舊版 Eidos 寫在那裡的 `api_key=` 行會保留但永遠不會被讀取。你可以刪掉它。 |
| Nexus 請求 | 傳送 | `api.nexusmods.com`,在你使用 Nexus 功能時:你的帳號名稱與 premium 狀態、模組與檔案細節、更新檢查、合集與下載連結。每次檢查更新都會讀取你的推薦與追蹤模組,並在你按 Endorse 或 Track 時寫入。模組需求、描述與更新日誌,以及合集搜尋,會送到 `api.nexusmods.com/v2/graphql`。每個請求都帶著你的存取權杖,並標明 Eidos 及其版本。 |
| Nexus 下載 | 傳送 | 你要求的檔案,來自下載連結所指名的 Nexus CDN 主機,存進實例的下載資料夾,每個檔案旁邊附一個 MO2 格式的 `.meta`。 |
| `nxm://` 連結 | 儲存 | `eidos nxm --register`(`install.sh` 會替你執行)會寫出 `~/.local/share/applications/eidos-nxm.desktop`,並透過 `xdg-mime` 把它設為 `nxm://` 處理器,讓網站上的 Mod Manager Download 按鈕把連結交給 Eidos。Arch 套件會在全系統安裝同樣的項目。 |
| LOOT 主清單 | 傳送 | `raw.githubusercontent.com/loot/...`,在某款遊戲第一次以 LOOT 排序時,以及你要求更新時。不會送出任何屬於你的資料。[GitHub 隱私權聲明](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| 工具執行階段 | 傳送 | 只在你安裝某個工具的前置需求時,而且只針對發行套件沒有附上的東西(單一檔案 `eidos-linux` 與從原始碼建置都不附任何東西):來自 `builds.dotnet.microsoft.com` 的 .NET 10 執行階段,以及來自 `download.visualstudio.microsoft.com` 的 Visual C++ 與 .NET 8 安裝程式,若與編進 Eidos 的 SHA-256 不符就拒絕;.NET 10 SDK,一律來自 `builds.dotnet.microsoft.com`,以同樣方式檢查;以及用於其他前置需求(.NET Framework 4.8、XACT、.NET 6 和 7)的 `winetricks`,它會從 Microsoft 與 winetricks 使用的其他主機下載它要安裝的東西。[Microsoft 隱私權聲明](https://www.microsoft.com/en-us/privacy/privacystatement) |
| 工作階段日誌 | 儲存 | `~/.local/share/Colony/Eidos/logs/`,權限模式 0600:每個實例十個工作階段,30 天後清除。你的家目錄寫成 `~`,使用者名稱寫成 `<user>`,所以日誌可以原樣貼進 issue。除非你自己送出,它們永遠不會離開你的機器。 |
| 執行紀錄 | 儲存 | `<instance>/logs/sessions/`:每次遊戲或工具執行的設定檔、已啟用的模組及其版本與 Nexus 檔案 id、外掛順序、每個設定檔 INI 的檢查碼、遊戲與 Eidos 版本、結束碼,以及這次執行建立的存檔。保留最新的 50 筆,`eidos sessions` 會讀取它們,`eidos pack` 不會打包它們。它們留在你的機器上。 |
| 更新報告 | 儲存 | `<instance>/logs/updates/<mod>.json`:上一次更新或 Replace 在該模組資料夾裡改變了什麼。`eidos pack` 不會打包它們。 |
| 捷徑 | 儲存 | `install.sh` 會在 `~/.local/share` 底下寫出 `eidos.desktop` 及其圖示;你建立的工具或設定檔捷徑會放到 `~/.local/share/applications`。 |
| 桌面通知 | 皆否 | 預設關閉。開啟時,它們透過 D-Bus(`org.freedesktop.Notifications`)送到你桌面的通知服務,並指出結束的工作。 |
| 你開啟的連結 | 皆否 | 模組頁面與其他連結會透過 `xdg-open` 在你自己的瀏覽器中開啟。 |
| 擴充 | 皆否 | 你安裝的[擴充](docs/guide/extensions.md)以獨立程式的身分在你的機器上執行。這張表不涵蓋它們做的事。 |

## 授權

Eidos 的原創程式碼採用 GPL-3.0-or-later 授權;見 [LICENSE](../../../LICENSE)。以下部分
採用不含「or later」選項的 GPL-3.0:

- `eidos-install` 中的 OMOD 腳本轉譯;請參閱其
  [上游作者致謝](../../../crates/eidos-install/src/install/omod/known_handlers/UPSTREAM.md);
- 建立在內附 nifly 函式庫之上的 `eidos-nif-preview` 輔助程式;請參閱其
  [元件授權與作者致謝](../../../crates/eidos-nif-preview/UPSTREAM.md);
- 載入順序程式碼所連結的 `esplugin` 與 `libloadorder` crate,它們宣告的授權是
  `GPL-3.0`。

執行檔中的其他 Rust crate 保留各自的授權(MIT、Apache-2.0、BSD 及類似授權)。發行
套件在 `licenses/crates/` 中附上它們的授權聲明,並附有每個 crate 及其授權的索引。

執行檔也內嵌了八個 Microsoft 自己發布的 DirectX 可轉散發 DLL(`d3dcompiler_47`、
`d3dcompiler_43`、`d3dx9_43` 與 `d3dx11_43`,32 位元與 64 位元各一),以 gzip 壓縮存放
(7.9 MB,而非 17.9 MB)。當某個模組或工具需要它們時,Eidos 會把它們解開到遊戲的前綴裡。
它們仍受 Microsoft 可轉散發條款約束;見它們的
[來源說明](../../../crates/eidos-gamefeatures/assets/PROVENANCE.md)。

發行套件還在 `runtimes/` 底下附上 Microsoft 的 Visual C++ 2015-2022 安裝程式、
.NET 8 Desktop Runtime 安裝程式和 .NET 10 執行階段 zip,與 Microsoft 發布的一致。它們的
條款在 `licenses/microsoft-runtimes/`(`vc_redist.txt`、`dotnet.txt`)。

### 致謝

- [ModOrganizer2](https://github.com/ModOrganizer2/modorganizer) 與
  [usvfs](https://github.com/ModOrganizer2/usvfs):Eidos 依循它們的行為,它的 MO2 相容性
  也對照它們的原始碼檢查過
- [LOOT](https://loot.github.io/):排序引擎,透過 libloot
- [Fluorine-Manager](https://github.com/SulfurNitride/Fluorine-Manager)、
  [Limo](https://github.com/limo-app/limo) 與其他 Linux 管理器:
  [project/landscape.md](../../../docs/project/landscape.md)(英文)把 Eidos 與它們逐一比較
