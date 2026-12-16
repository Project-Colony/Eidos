<!-- eidos-i18n: source=README.md sha=38e5a9b2ca920843d915c64d86cd6b89d8719221 -->

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/brand/png/eidos-logo-1024.png">
  <img src="../../../assets/brand/png/eidos-logo-light-1024.png" alt="Eidos 标志:一个横杠断开的 E,旁边是一个空心菱形" width="280">
</picture>

# Eidos

原生 Linux 模组管理器,用起来像 Mod Organizer 2,
从不写入你的游戏文件夹。

[![Latest release](https://img.shields.io/github/v/release/Project-Colony/Eidos?label=release&color=801f2c)](https://github.com/Project-Colony/Eidos/releases/latest)
[![CI](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-801f2c)](../../../LICENSE)
[![Platform: Linux](https://img.shields.io/badge/platform-linux-801f2c)](#安装)
[![Colony app: system](https://img.shields.io/badge/Colony-system-801f2c)](https://github.com/Project-Colony/Colony)

[安装](#安装) | [Steam 启动选项](#steam-启动选项) | [支持的游戏](#支持的游戏) | [文档](docs/README.md) | [翻译](#翻译) | [隐私](#隐私) | [发行版](https://github.com/Project-Colony/Eidos/releases)

</div>

在 Linux 上,Mod Organizer 2 运行在 Wine 里。Limo 往游戏文件夹里写链接,
Fluorine-Manager 挂载一份系统上每个程序都看得见的模组视图。Eidos 是一个原生程序,
每次启动时为你的模组建立一份合并视图:一个位于挂载命名空间内、只有游戏的进程看得见的
FUSE 挂载。不往游戏文件夹里复制任何东西,所以崩溃之后没有什么要清理。Eidos 带有
Skyrim、Fallout、Oblivion、Morrowind、Starfield 和 Enderal 的游戏定义,也带有
Stellar Blade、Stardew Valley、7 Days to Die 和 Crimson Desert 的定义。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/screenshots/main-window.png">
  <img src="../../../assets/screenshots/main-window-light.png" alt="Eidos 主窗口,打开的是一个 Skyrim Special Edition 实例。左侧:按优先级排列的模组列表,分在名为 Essentials、User Interface 和 Gameplay 的彩色分隔符下,底部是 Overwrite 行。右侧:Plugins 标签页,显示加载顺序、每个插件的模组索引和一个 Sort with LOOT 按钮。" width="100%">
</picture>

> [!NOTE]
> 作者每天都通过 Eidos 玩 Skyrim SE,带着 SKSE、script extender 预加载器、
> Creation Club、LOOT 排过序的加载顺序和按配置档案分开的存档。目前只有这一个游戏系列在
> 真实游玩中得到验证。另外十款 Bethesda 游戏和四款其他游戏已经接好线,需要测试者
> (见[支持的游戏](#支持的游戏))。这些游戏的测试结果请提交到
> [issue 跟踪器](https://github.com/Project-Colony/Eidos/issues)。

## 为什么是 Eidos

- 合并视图位于一个私有的挂载命名空间里,只有游戏的进程树看得见它。其他程序,
  包括第二个游戏,看到的是真实的游戏文件夹。游戏退出或被杀掉,或者机器断电时,
  命名空间随它的进程一起消失。
- 每个配置档案拥有自己的 `modlist.txt`、`plugins.txt`、`loadorder.txt`、INI 和存档,
  所有配置档案共用同一个 `mods/` 文件夹。启动时,配置档案的插件文件和存档文件夹会被
  bind-mount 到游戏自己的路径上,所以切换配置档案会同时切换加载顺序和存档。
- Eidos 不安装 setuid 辅助程序或系统守护进程,既不需要 `sudo setcap`,也不需要改
  `/etc/fuse.conf`。FUSE 守护进程以你的用户身份为一次启动而运行,并随游戏退出。
- 每次运行之前,Eidos 都会保存一份加载顺序的快照。如果一次崩溃损坏了 `plugins.txt`,
  Diagnostics 标签页会把它与快照比较,*Restore the pre-session order* 会把旧顺序放回去。
  如果游戏留下一个所有插件都被关闭的 `plugins.txt`,Eidos 会保留配置档案的加载顺序,
  并说明原因。
- *Test run* 用配置档案的模组、不带模组,或只带选中且已启用的模组及其 master 来启动游戏。
  这次运行的存档、INI 改动、插件状态、Overwrite 输出和日志都进入 `<instance>/test-run/`,
  游戏退出时你对每一组决定保留还是丢弃。这些之外的写入(例如写到 Wine 注册表)不会被重定向
  ([测试运行](docs/guide/usage.md#测试运行))。
- Eidos 在挂载时为只读的层建立一次索引,所以找一个文件只是一次哈希查找,而不是在每个
  模组文件夹里检查一遍。在一个正常游玩的真实 Skyrim SE 实例上,这让读取存档从约 20 秒
  降到 6 或 7 秒,单次会话的目录扫描从 560 万次降到 33.5 万次
  ([internals/performance.md](../../../docs/internals/performance.md),英文)。

### 它与其他方案的对比

| | Eidos | Wine 里的 MO2 | Fluorine-Manager | Limo / 链接部署类 |
|---|---|---|---|---|
| 管理器原生运行 | 是 | 否,Wine 里的 Windows 程序 | 是(Qt 移植) | 是 |
| 游戏目录不受触碰 | 是,始终 | 是 | 是 | 否,会往里写链接 |
| 合并视图对谁可见 | 只有游戏 | 只有游戏 | 整个系统 | 不适用 |
| 崩溃后需要清理 | 无 | 无 | 残留挂载恢复 | 手动取消部署 |
| Root 模组(ENB、预加载器) | 是,原生 | 需要插件 | 需要插件 | 部分支持 |
| 需要的权限 | 无 | 无 | 改 `/etc/fuse.conf` | 无 |

[project/landscape.md](../../../docs/project/landscape.md)(英文)有一张涵盖所有 Linux
方案的更长的表。

## 用起来像 Mod Organizer 2

主窗口采用 MO2 的双栏布局。左侧的模组列表按优先级排列:列表中靠下的模组在文件冲突中胜过
它上面的模组。底部的 Overwrite 行胜过所有模组,它存放游戏和你的工具通过合并视图写入的
文件。右侧栏有显示加载顺序的 Plugins 标签页,以及 Data、Conflicts、Overwrite、Archives、
Saves、Downloads 和 Diagnostics 标签页。配置档案、分隔符、分类和首次启动向导的用法与
MO2 相同。

Eidos 读写 MO2 自己的文件,所以 MO2 的配置可以直接沿用:

- 用 CLF3 或 Jackify 安装的 Wabbajack 列表,或另一个 MO2 实例,会作为便携 Eidos 实例打开。
  Eidos 读取它的 `mods/` 文件夹、每个 `profiles/<name>/modlist.txt` 和插件列表,并保留它的
  `ModOrganizer.ini`。
- Eidos 原地编辑模组的 `meta.ini`,不改动的每个键都逐字节保留,所以来自 MO2 的版本、
  Nexus id、分类和点赞状态原样保留。
- 隐藏的文件带 MO2 的 `.mohidden` 后缀,分类目录就是 MO2 的 `categories.dat` 和
  `nexuscatmap.dat`,每个 Nexus 下载旁边都有一个 MO2 格式的 `.meta` 文件。
- 配置档案菜单里的 *Import from MO2* 接管一个 MO2 配置档案的模组顺序和加载顺序
  (终端里是 `eidos import <game> <mo2-profile>`)。Executables 对话框里的
  *Import from ModOrganizer.ini* 添加 Wabbajack 列表或 MO2 实例的工具
  (`eidos tool <game> import-mo2 --write`)。`eidos export` 写出 MO2 的 CSV 格式。

## 一次启动的每一步

```mermaid
flowchart TB
    accTitle: 通过 Eidos 启动游戏的过程
    accDescr: 商店启动 eidos-gui,eidos-gui 运行 eidos play。eidos play 创建一个私有挂载命名空间,并在游戏的 Data 路径上放置一个 FUSE 联合,由 Overwrite、模组和游戏自己的 Data 文件夹组成。游戏读取合并视图,它的写入落进 Overwrite。其他程序只看到真实的游戏文件夹,而这个文件夹从不被写入。

    STORE["Steam、Heroic 或 Legendary<br/>eidos-gui %command% 或包装程序"]
    GUI["eidos-gui<br/>窗口,不挂载任何东西"]
    CLI["eidos play<br/>挂载、运行游戏、卸载"]

    subgraph NS["私有挂载命名空间,每次启动一个"]
        subgraph STACK["Data 联合,最高层在前"]
            OW["Overwrite<br/>可写的层"]
            MODS["已启用的模组<br/>按优先级,最上面的胜出"]
            BASE["游戏 Data<br/>最低层"]
        end
        VIEW["合并视图<br/>FUSE,位于游戏自己的 Data 路径"]
        GAME["Proton 和游戏"]
    end

    DISK[("磁盘上的游戏文件夹<br/>从不写入")]
    OTHER["其他程序<br/>文件管理器、备份、第二个游戏"]

    STORE --> GUI
    GUI -->|Run| CLI
    CLI -->|创建| NS
    OW ~~~ MODS ~~~ BASE
    STACK --> VIEW
    VIEW -->|提供给| GAME
    GAME -.->|新增和改动的文件| OW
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

酒红色的方框是 Eidos 的组成部分。带铜色边框的 Overwrite 是唯一可写的层。

1. 商店带着游戏的命令启动 `eidos-gui`:Steam 通过游戏的启动选项,Heroic 或 Legendary
   通过被设为游戏包装程序的 Eidos。此时还没有挂载任何东西。
2. *Run* 启动 `eidos play`,它创建一个私有挂载命名空间。
3. 在命名空间内,`eidos play` 把游戏真实的 Data 文件夹作为最低层 bind-mount 进实例,
   并在游戏自己的 Data 路径上挂载合并视图:已启用的模组按优先级位于 Data 文件夹之上,
   Overwrite 在最上面,是唯一可写的层。
4. 配置档案的存档和插件文件被 bind-mount 到游戏的路径上。需要 root 模组时,第二个联合
   覆盖游戏根目录。
5. Proton 和游戏在命名空间内,按商店传来的命令启动。Eidos 从不自己用 Proton 启动游戏。
   游戏退出时,命名空间及其挂载随之消失。

[internals/architecture.md](../../../docs/internals/architecture.md)(英文)解释了设计,
以及为什么用 FUSE。

## 它做什么

<table>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/conflicts-pane.png" width="100%" alt="Conflicts 标签页:七个互相冲突的模组,以及每个模组赢下的争用文件数;接着是所选模组 Skyrim 202X 的八个争用贴图文件,每个都标明它胜出,或输给 Cathedral Landscapes 或 Majestic Mountains;还有一个档案内部文件冲突及其胜出者"><br><sub>Conflicts:每个争用文件,以及赢下它的模组</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/executables-dialog.png" width="100%" alt="选中 DynDOLOD 的 Executables 对话框:它的路径,它的前置组件(三个随 Eidos 附带的 DLL,以及未找到的 .NET 10),保持为 Overwrite 的 Capture output into,以及 Pin to top、Hide from picker 和 Desktop shortcut 按钮"><br><sub>Executables:工具的前置组件,以及它的输出去向</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/data-pane.png" width="100%" alt="Data 标签页:以树形显示合并后的 Data 文件夹,标出提供每个文件夹和文件的模组或 Overwrite,每行都有 Reveal、View 和 Hide 按钮"><br><sub>Data:以树形显示的合并视图,以及每个文件来自哪个模组</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/diagnostics-pane.png" width="100%" alt="未发现问题的 Diagnostics 标签页:卡片依次是带 Freeze this version 按钮的游戏文件、窗口大小、FUSE passthrough、九个无法检查记录上限的插件、master、留在 Overwrite 里的生成文件、带 Rebuild prefix 按钮的 Proton 版本、一个没有插件加载的档案,以及已加载的八个 script extender 插件"><br><sub>Diagnostics:运行前后检查的内容</sub></td>
  </tr>
  <tr>
    <td colspan="2" valign="top"><img src="../../../assets/screenshots/fomod-installer-top.jpg" width="100%" alt="处于 2 步中第 1 步的 FOMOD 安装程序:在 1K、2K 或 4K 贴图之间选择,两个可选附加项,所选选项的预览图和描述"><br><sub>FOMOD 安装程序,带选项的图片和描述</sub></td>
  </tr>
</table>

### 模组与插件

- Eidos 安装简单压缩包、FOMOD 向导、Wrye Bash 的 BAIN 包、带有受支持 OBMM 脚本的 OMOD
  容器,其余的都交给手动选择器。重新安装或更新 FOMOD 模组时,向导会按上次安装的回答打开。
- Root 模组(script extender 预加载器、ENB、Engine Fixes)不需要 Root Builder 插件就能工作。
- 加载顺序内置 LOOT 排序、与游戏计算方式一致的模组索引、缺失 master 的警告,并把你的 DLC
  和 Creation Club 内容显示为未管理的条目。被 LOOT 标记为 dirty 的插件,由 xEdit 的
  QuickAutoClean 清理进一个 `Cleaned plugins` 模组,绝不原地修改。
- Ctrl+Z 和 Ctrl+Shift+Z 撤销和重做对模组列表和加载顺序的改动。对于 Skyrim 和 Fallout 4
  的存档,禁用或移除一个被配置档案最新三个存档之一用到的模组时,会先询问并点出插件。

模组列表的列、筛选器和鼠标手势见 [usage.md](docs/guide/usage.md#模组列表),
窗口的每个标签页见[标签页](docs/guide/usage.md#标签页)。

### 实例与配置档案

- 实例可以是全局的,放在 `~/.local/share/Colony/Eidos/instances/` 下,也可以是便携的:
  一个可以放在任何地方、随意移动的自包含文件夹,和 MO2 的便携实例一样。窗口、Steam 启动
  和每条 CLI 命令都使用你上次用过的那个,而且每条命令都接受实例文件夹来代替游戏 id
  ([usage.md](docs/guide/usage.md#实例全局与便携))。
- 存档属于配置档案。对于 Skyrim 和 Fallout 4 的存档,Eidos 会把每个存档与你当前的插件
  比对,并提供一个按钮来启用它所需要的东西。每次会话之后,最新的存档会被复制回前缀,
  供 Steam Cloud 使用。
- 实例可以从游戏文件夹的副本运行游戏:Wabbajack 列表自己的副本,或
  *Freeze this version* 制作的副本,这样商店更新不会改变游戏所运行的文件
  ([usage.md](docs/guide/usage.md#游戏文件商店安装或副本))。
- 配置档案可以为它的游戏和工具运行带上启动变量和包装程序,*Backups* 保留它的模组列表、
  加载顺序和 INI 的还原点。`eidos sessions` 列出已记录的运行,并把其中一个与当前状态比较。
- Eidos 1.18.4 及更早版本把文件放在 `~/.config/eidos/`、`~/.local/share/eidos/` 和
  `~/.local/state/`。更新的版本第一次启动时,会把它们迁移到[隐私](#隐私)下列出的
  Colony 文件夹([internals/paths.md](../../../docs/internals/paths.md#moving-off-the-old-layout),英文)。

### Nexus

- 在浏览器中登录 Nexus 后,Eidos 可以接收网站的 Mod Manager Download 链接、检查更新并
  显示作者。`eidos nxm --register`(`install.sh` 会替你运行)让 Eidos 成为 `nxm://` 处理器。
- 更新沿着作者在 Nexus 上设定的后继链走,用新文件替换模组的文件夹,并提供旧文件夹的备份。
  模组保留它的优先级和启用状态,安装时存储的 FOMOD 回答会被重放。
- 合集按它们的配方安装,进度可以中断后继续,并报告 Eidos 不支持的步骤。在免费账户上,
  Eidos 依次打开每个缺失的必需文件的 Nexus 页面,由你按下页面上的下载按钮
  ([usage.md](docs/guide/usage.md#安装-nexus-集合))。
- *Offline mode*(Preferences, Nexus)会停止访问 Nexus,以及每天一次的发行版检查。

### 工具

- xEdit、BodySlide、DynDOLOD 和其他模组工具穿过合并视图,在游戏的 Wine 前缀里运行
  (Steam 的 Proton 前缀,或 Heroic 建好的那个)。它们写入的内容落进 Overwrite,
  *Create mod...* 把它移进一个新模组。
- 对于 Skyrim SE,Eidos 会在游戏文件夹里、某个模组里,或者你放在游戏旁边的工具文件夹里
  找到 SSEEdit、SSEEdit QuickAutoClean、PGPatcher、Pandora、Nemesis、FNIS、BodySlide、
  DynDOLOD、TexGen、xLODGen、Synthesis 和 BethINI Pie,并为每个配上它需要的运行时。
  其他游戏有各自的列表。
- 在你安装某个工具的前置组件之前,什么也不会下载。发行版捆绑包带有 Microsoft 的
  Visual C++ 2015-2022 和 .NET 8 Desktop Runtime 安装程序,以及 .NET 10 运行时。
  没有捆绑包时,Eidos 从 Microsoft 下载同样的文件,每个都按 Eidos 内置的 SHA-256 核对。

[guide/tools.md](docs/guide/tools.md) 介绍每个工具的设置、运行时和输出。

### 诊断

Diagnostics 标签页列出缺失的 master、没有插件加载的档案、模组列表漂移和损坏的加载顺序,
以及一次运行之后 script extender 的日志列为已加载的插件。其他卡片检查 script extender
是否与游戏版本相符,以及 Steam 启动选项、Proton 版本、DLSS 所需的 `PROTON_ENABLE_NVAPI`、
`enblocal.ini`、`vm.max_map_count` 和上一次会话的崩溃日志;所有卡片列在
[troubleshooting.md](docs/guide/troubleshooting.md#health-卡片)。

*Find the mod behind a problem* 每次用一半的嫌疑模组重复测试运行,所以 200 个嫌疑对象
大约需要 8 次运行([usage.md](docs/guide/usage.md#找出问题背后的模组))。
`eidos check <instance> [--json]` 运行不需要窗口的检查,发现问题时以 1 退出。
*Copy report* 复制一份报告,你的主目录写作 `~`,用户名写作 `<user>`;Data 标签页上的
*Save tree* 写出合并后的 Data 树并注明每个文件的来源,按同样方式脱敏。

## 支持的游戏

| 游戏 | 状态 | 说明 |
|---|---|---|
| Skyrim Special Edition 和 Anniversary Edition | 每天游玩 | SKSE、预加载器、Creation Club、LOOT |
| Fallout 4 | 端到端接好,需要测试者 | 自动换用 F4SE、archive invalidation、星号加载顺序、LOOT、`.fos` 存档([guide/fallout4.md](docs/guide/fallout4.md)) |
| Skyrim LE、Skyrim VR、Enderal SE、Fallout 4 VR、Starfield | 已接好,需要测试者 | |
| Fallout 3、Fallout NV、Oblivion、Morrowind | 已接好,需要测试者 | 游戏按文件日期排列插件;Eidos 只在挂载内设置这些日期,每个配置档案一份顺序 |
| Stellar Blade | 已接好,需要测试者 | `~mods` 里的 Unreal `.pak` 模组 |
| Stardew Valley | 已接好,需要测试者 | SMAPI 模组,SMAPI 需单独安装;仅限在 Proton 下运行的 Windows 版 |
| 7 Days to Die | 已接好,需要测试者 | 游戏旁边的 `Mods/` 文件夹 |
| Crimson Desert | 已接好,需要测试者 | 仅代码模组(ASI、ReShade、`bin64` 里的加载器 DLL);不支持 PAZ 数据模组 |

一个游戏就是一个 TOML 文件,你自己的可以放进 `~/.config/Colony/Eidos/games/` 而无需重新
构建([internals/adding-games.md](../../../docs/internals/adding-games.md),英文)。

## 安装

你需要:

- x86_64 Linux。发行版二进制文件需要 glibc 2.39 或更新版本。
- FUSE 3:`PATH` 中的 `fusermount3`,以及你的用户能打开的 `/dev/fuse`。
- 用于模组压缩包的 7-Zip 二进制文件(`7z`、`7zz` 或 `7za`)。
- 一个已由商店启动过一次、因而已有 Wine 前缀的 Proton 游戏。Eidos 会检测
  [支持的游戏](#支持的游戏)中每款游戏的 Steam 版本。它也检测 Skyrim SE 的 GOG 和 Epic
  版本、Fallout 3 和 Fallout: New Vegas 的 Epic 版本,以及 Stardew Valley 的 GOG 版本,
  这些通过 Heroic 或 Legendary 运行。
- 非特权用户命名空间。当某个内核设置阻止它们时(`kernel.unprivileged_userns_clone=0`、
  `user.max_user_namespaces=0`,或 AppArmor 的 `kernel.apparmor_restrict_unprivileged_userns=1`),
  启动错误会点出这个设置,并给出修改它的 `sudo sysctl` 命令。

然后:

1. 从 Colony 安装 Eidos,或者从[最新发行版](https://github.com/Project-Colony/Eidos/releases/latest)
   下载 `eidos-linux-bundle.tar.gz`,解包后运行 `./install.sh`
   (见[直接下载二进制文件](#直接下载二进制文件))。
2. 在 Steam 中右键点击游戏,打开属性,把启动选项设为 Eidos 的绝对路径加上 `%command%`,
   如下表所示。
3. 按下开始游戏。Eidos 会在该游戏的实例上打开。安装模组,用 LOOT 排序,然后按 *Run*
   让游戏穿过合并视图启动。

| 安装方式 | 启动选项或包装程序 | 指南 |
|---|---|---|
| Colony | `~/.local/share/Colony/apps/Eidos/eidos-linux %command%` | [通过 Colony](docs/guide/install.md#通过-colony) |
| 发行版捆绑包 | `~/.local/bin/eidos-gui %command%`,用 `./install.sh --system` 安装后则是 `/usr/local/bin/eidos-gui %command%` | [发行版捆绑包](docs/guide/install.md#发行版捆绑包) |
| Arch 软件包 | `/usr/bin/eidos-gui %command%` | [Arch](docs/guide/install.md#arch) |
| 用 `just install` 从源码构建 | `~/.local/bin/eidos-gui %command%` | [从源码构建](docs/guide/install.md#从源码构建) |
| Heroic,用于上面的 GOG 和 Epic 版本 | 在 Heroic 中该游戏的设置里添加一个包装程序,可执行文件填 `eidos-gui`(或 `eidos-linux`)的绝对路径,不带参数 | [启动游戏](docs/guide/usage.md#启动游戏) |
| 单独使用 Legendary | 在 `~/.config/legendary/config.ini` 中该游戏的 `[<app>]` 段或 `[default]` 段下,写 `wrapper =` 加上 `eidos-gui`(或 `eidos-linux`)的绝对路径 | [启动游戏](docs/guide/usage.md#启动游戏) |

### 通过 Colony(推荐)

在 [Colony](https://github.com/Project-Colony/Colony) 里搜索 Eidos 并安装。更新通过启动器
送达。Colony 只安装一个文件 `eidos-linux`:它是窗口,而通过名为 `eidos` 的链接调用时,
它也是 `eidos` 命令行。该文件既不带发行版捆绑包里的 NIF 模型预览辅助程序,也不带其中的
Microsoft 运行时。没有辅助程序时,预览窗格会显示一条提示,其他一切照常工作;你安装某个
工具的前置组件时,Eidos 会从 Microsoft 下载运行时。[install.md](docs/guide/install.md#通过-colony)
解释了 `eidos` 链接和 Nexus 下载处理器。

### Arch Linux

Eidos 不在 AUR 上。在本仓库的克隆里,PKGBUILD 会把当前的 `main` 构建为 `eidos-git`
软件包:

```bash
cd packaging && makepkg -si
```

它把 `eidos`、`eidos-gui`、`eidos-nif-preview`、`eidos-fuse` 和 `eidos-launch` 安装到
`/usr/bin`,附带一个系统范围的 `nxm://` 处理器、一个桌面条目和图标,并依赖 `fuse3`、
`7zip` 和 `xdg-utils`。它不附带 `runtimes/` 文件夹,所以工具需要 Microsoft 运行时时才会
下载。要更新,再次运行 `makepkg -si`。

### 直接下载二进制文件

从[最新发行版](https://github.com/Project-Colony/Eidos/releases/latest)获取一个资产:

| 资产 | 它是什么 |
|---|---|
| `eidos-linux` | 整个程序合为一个文件,与 Colony 安装的相同 |
| `eidos-linux-bundle.tar.gz` | `eidos`、`eidos-gui`、NIF 预览辅助程序、Visual C++ 2015-2022 和 .NET 8 Desktop Runtime 安装程序以及 .NET 10 运行时、图标、许可声明,以及一个注册桌面条目和 Nexus 下载处理器的安装程序 |

先按[代码签名策略](#代码签名策略)所示校验下载的文件,然后:

```bash
tar xzf eidos-linux-bundle.tar.gz
cd eidos-linux-bundle
./install.sh
```

安装程序不需要 sudo,会把二进制文件放进 `~/.local/bin`,并把捆绑包的 `runtimes/` 复制到
`~/.local/share/Colony/Eidos/runtimes`。它的选项(`--system`、`--bindir DIR`、
`--from DIR`,以及用于实验性 FUSE passthrough 的 `--cap`)见
[install.md](docs/guide/install.md#发行版捆绑包)。

Eidos 不会自行更新。要更新,运行新捆绑包的 `install.sh`(其他途径见
[更新](docs/guide/install.md#更新))。有更新的发行版时,菜单栏的 Help 之后会出现指向其
发行说明的链接;Eidos 何时检查,见[隐私](#隐私)下的发行版检查一行。

### 从源码构建

```bash
git clone https://github.com/Project-Colony/Eidos && cd Eidos
just build
just install
```

需要 Rust 1.100 或更新版本,外加 `just`、CMake 3.20 或更高版本,以及用于 NIF 预览辅助程序
的 C++17 编译器。`just build` 使用 release 配置,即一个代码生成单元和 fat LTO,
`just profile=dev build` 编译更快。[install.md](docs/guide/install.md#从源码构建) 列出了
构建时间、二进制文件大小,以及不用 `just` 的命令。

### Steam 启动选项

Eidos 是作为游戏的启动命令运行的,这正是它能在游戏启动前完成挂载的原因。大多数配置只需要
这一行:

```
~/.local/bin/eidos-gui %command%
```

> [!IMPORTANT]
> Steam 不读取你的 `PATH`。请写上你安装位置的绝对路径,即[安装](#安装)下的表格所列的
> 路径。通过 Colony 安装时,它是 `~/.local/share/Colony/apps/Eidos/eidos-linux`。

如果你不是按开始游戏,而是自己打开 Eidos,*Run* 会把游戏交给它的商店:运行
`steam -applaunch <appid>`、打开一个 `heroic://launch` 链接,或运行
`legendary launch <app>`。随后商店应用启动选项或包装程序,再次启动 Eidos,你在那个窗口里
按 *Run*。商店的设置缺失时,*Run* 什么也不启动,并显示要添加哪项设置。打开
*Start the game at once when a store opens Eidos*(Preferences,默认关闭)后,Eidos 会运行
Diagnostics 检查,并在没有需要处理的事情时不显示窗口直接启动游戏。

环境变量放在这一行前面,可以组合使用。

| 你想要 | 放在这一行前面 |
|---|---|
| 配合 Community Shaders 的 DLSS | `PROTON_ENABLE_NVAPI=1`。没有它,DLSS 不会启动,也不会出现任何错误;完整清单见 [guide/graphics.md](docs/guide/graphics.md) |
| 屏幕上的 FPS 计数 | `DXVK_HUD=fps` |
| 驱动级插帧,零模组(RTX 40/50) | `NVPRESENT_ENABLE_SMOOTH_MOTION=1`,绝不要和 Community Shaders 自带的帧生成一起用 |
| 用于缺陷报告的详细日志 | `EIDOS_LOG=debug`(会话日志落在 `~/.local/share/Colony/Eidos/logs/`) |
| 把这次启动钉在某个便携实例上 | `EIDOS_INSTANCE=/path/to/folder`。没有它,Eidos 会打开你上次用过的实例 |
| 开着 *Start the game at once* 时,为某一次启动显示窗口 | `EIDOS_WINDOW=1` |

对于带 DLSS 和帧生成的 Community Shaders,这一行变成:

```
PROTON_ENABLE_NVAPI=1 ~/.local/bin/eidos-gui %command%
```

同样的变量也可以放进配置档案的启动变量,这样它们按配置档案保存,并且也适用于工具运行
([usage.md](docs/guide/usage.md#每个配置档的变量与包装程序))。挂载的调试开关
(`EIDOS_FUSE_STATS`、`EIDOS_FUSE_THREADS`、`EIDOS_FUSE_TRACE`,以及缓存与索引的二分排查
开关)见 [troubleshooting.md](docs/guide/troubleshooting.md#诊断-vfs),
[为什么 passthrough 默认关闭](docs/guide/troubleshooting.md#为什么-passthrough-默认关闭)
介绍 `EIDOS_FUSE_PASSTHROUGH`。

## 文档

一切都在 [docs/](docs/) 里,[docs/README.md](docs/README.md) 按读者编了索引。大多数人需要
的页面:

| 文档 | 内容 |
|---|---|
| [guide/install.md](docs/guide/install.md) | 把 Eidos 装到你的机器上,并让 Steam 指向它 |
| [guide/usage.md](docs/guide/usage.md) | 命令行和图形界面,从头到尾 |
| [guide/tools.md](docs/guide/tools.md) | xEdit、BodySlide、DynDOLOD:如何添加,以及由工具名称决定的运行时 |
| [guide/fallout4.md](docs/guide/fallout4.md) | Fallout 4:为什么它不需要启动上的变通办法、各版本分支、NVIDIA 武器碎片崩溃 |
| [guide/graphics.md](docs/guide/graphics.md) | Community Shaders、DLSS 和帧生成:启动选项,以及会让它们不报错就停止工作的设置 |
| [guide/troubleshooting.md](docs/guide/troubleshooting.md) | 看起来不对劲时:开关、计数器、已知问题 |

[SECURITY.md](../../../SECURITY.md)(英文)有安全策略以及如何上报漏洞。

## 翻译

玩家需要的页面已翻译成 15 种语言。英文是准绳:当译文与它不一致时,以英文文件为准。

[Français](../fr/README.md) | [Русский](../ru/README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | [Português (BR)](../pt-BR/README.md) | [简体中文](README.md) | [Polski](../pl/README.md) | [Italiano](../it/README.md) | [Українська](../uk/README.md) | [日本語](../ja/README.md) | [繁體中文](../zh-TW/README.md) | [Čeština](../cs/README.md) | [한국어](../ko/README.md) | [Türkçe](../tr/README.md) | [Nederlands](../nl/README.md)

其余的一切是英文:`docs/internals/`、`docs/project/`、`CHANGELOG.md` 和 `SECURITY.md`。
每份译文都带着它所依据的英文文件的哈希,过期的译文在更新并重新盖章之前,CI 会一直失败
([internals/contributing.md](../../../docs/internals/contributing.md#build-and-test),英文)。

## 代码签名策略

每一个发行版资产都由 Project Colony 组织在 CI 中签名,从不在开发者的机器上签名。在
发行版页面上,每个资产旁边都有:

| 文件 | 它是什么 |
|---|---|
| `<asset>.sig` | 用组织的发行密钥对资产做出的 ed25519 签名 |
| `<asset>.meta` | 三行内容,把资产与它的文件名、sha256 和发行版本绑定在一起 |
| `<asset>.meta.sig` | 对 `.meta` 的 ed25519 签名 |

私钥是组织的机密,只由共享的
[sign-and-publish 工作流](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/.github/workflows/sign-and-publish.yml)
在一个什么都不构建的作业里使用;编译 Eidos 的那些作业永远见不到它。
Colony 在安装或更新 Eidos 之前会检查全部三个文件,并拒绝比已安装版本更旧的发行版。
要用 OpenSSL 3 自己校验下载的文件(同样的命令适用于每一个资产):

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

发行版如何构建、签名和发布:
[design/releases.md](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/design/releases.md#5-signing)(英文)。

## 隐私

Eidos 不发送遥测、不做分析,也不发送崩溃报告。除了下表列出的服务器之外,它不连接任何服务器,而且只为表中所写的那个
操作去连接。Offline mode(Preferences, Nexus)会停止与 Nexus 的一切连接,以及每天一次的发行版检查。

| 数据 | 存储或发送 | 在哪里,以及为什么 |
|---|---|---|
| 偏好设置、实例列表、游戏定义和扩展清单 | 存储 | `~/.config/Colony/Eidos/` |
| 实例、工具运行时、会话日志 | 存储 | `~/.local/share/Colony/Eidos/`,或你为便携实例选择的文件夹 |
| LOOT 主列表 | 存储 | `~/.cache/Colony/Eidos/loot/` |
| 发行版检查 | 发送 | 启动时,每天最多一次,向 `api.github.com/repos/Project-Colony/Eidos/releases/latest` 发一个请求。Eidos 只读取发行版标签,什么也不下载。它默认开启,可在 Preferences 里关闭,在 Offline mode 下以及对装在 `/usr` 下(`/usr/local` 之外)、由包管理器更新的副本会被跳过。[GitHub 隐私声明](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Nexus 登录 | 发送 | 登录会在你的浏览器里打开 `users.nexusmods.com`,它把结果交回给 Eidos 仅为这次登录而在 `127.0.0.1` 上开启的监听端。随后 Eidos 在 `users.nexusmods.com/oauth/token` 把它换成令牌,并获取 Nexus 用来签署这些令牌的公钥。[Nexus Mods 隐私政策](https://help.nexusmods.com/article/20-privacy-policy) |
| Nexus 凭据 | 存储 | 访问令牌和刷新令牌,保存在 `~/.config/Colony/Eidos/nexus.ini` 中,权限为 0600。更早的 Eidos 写在那里的 `api_key=` 行会被保留,但永远不会被读取。你可以删掉它。 |
| Nexus 请求 | 发送 | `api.nexusmods.com`,在你使用某个 Nexus 功能时:你的账号名和高级会员状态、模组与文件详情、更新检查、合集和下载链接。你的点赞和追踪的模组在每次更新检查时读取,在你按 Endorse 或 Track 时写入。模组的前置要求、描述和更新日志,以及集合搜索,发往 `api.nexusmods.com/v2/graphql`。每个请求都带着你的访问令牌,并写明 Eidos 及其版本。 |
| Nexus 下载 | 发送 | 你请求的文件,来自下载链接指明的 Nexus CDN 主机,保存在实例的下载文件夹里,每个文件旁边都有一个 MO2 格式的 `.meta`。 |
| `nxm://` 链接 | 存储 | `eidos nxm --register`(`install.sh` 会替你运行)写入 `~/.local/share/applications/eidos-nxm.desktop`,并通过 `xdg-mime` 让它成为 `nxm://` 处理器,这样网站上的 Mod Manager Download 按钮就会把链接交给 Eidos。Arch 软件包会在系统范围内安装同样的条目。 |
| LOOT 主列表 | 发送 | `raw.githubusercontent.com/loot/...`,在某个游戏第一次 LOOT 排序时,以及每当你请求更新时。不会发送任何属于你的东西。[GitHub 隐私声明](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| 工具运行时 | 发送 | 只在你安装某个工具的前置组件时,而且只针对发行版捆绑包没有附带的东西(单文件 `eidos-linux` 和源码构建都不附带任何东西):来自 `builds.dotnet.microsoft.com` 的 .NET 10 运行时,以及来自 `download.visualstudio.microsoft.com` 的 Visual C++ 和 .NET 8 安装程序,与 Eidos 内置的 SHA-256 不一致即拒绝;.NET 10 SDK,始终来自 `builds.dotnet.microsoft.com`,并按同样方式核对;以及用于其他前置组件(.NET Framework 4.8、XACT、.NET 6 和 7)的 `winetricks`,它会从 Microsoft 和 winetricks 使用的其他主机下载它要安装的东西。[Microsoft 隐私声明](https://www.microsoft.com/en-us/privacy/privacystatement) |
| 会话日志 | 存储 | `~/.local/share/Colony/Eidos/logs/`,权限 0600:每个实例保留十次会话,30 天后清除。你的主目录写作 `~`,用户名写作 `<user>`,所以日志可以原样贴进 issue。除非你自己发送,它们永远不会离开你的机器。 |
| 运行记录 | 存储 | `<instance>/logs/sessions/`:每次游戏或工具运行的配置档案、已启用的模组及其版本和 Nexus 文件 id、插件顺序、每个配置档案 INI 的校验和、游戏和 Eidos 的版本、退出码,以及这次运行创建的存档。保留最新的 50 条,`eidos sessions` 读取它们,`eidos pack` 把它们排除。它们留在你的机器上。 |
| 更新报告 | 存储 | `<instance>/logs/updates/<mod>.json`:上一次更新或 Replace 对该模组文件夹做了什么改动。`eidos pack` 把它们排除。 |
| 快捷方式 | 存储 | `install.sh` 把 `eidos.desktop` 及其图标写到 `~/.local/share` 下;你创建的工具或配置档案快捷方式放在 `~/.local/share/applications`。 |
| 桌面通知 | 都不 | 默认关闭。打开时,它们通过 D-Bus(`org.freedesktop.Notifications`)发给你桌面的通知服务,并点出结束的那项任务。 |
| 你打开的链接 | 都不 | 模组页面和其他链接通过 `xdg-open` 在你自己的浏览器里打开。 |
| 扩展 | 都不 | 你安装的[扩展](docs/guide/extensions.md)作为它们自己的程序在你的机器上运行。本表不涵盖它们做的事。 |

## 许可

Eidos 的原创代码采用 GPL-3.0-or-later 许可证;见 [LICENSE](../../../LICENSE)。以下部分采用不带“或更新版本”选项的
GPL-3.0:

- `eidos-install` 中的 OMOD 脚本转译;见其
  [上游作者致谢](../../../crates/eidos-install/src/install/omod/known_handlers/UPSTREAM.md);
- 基于内置的 nifly 库构建的 `eidos-nif-preview` 辅助程序;见其
  [组件许可证和作者致谢](../../../crates/eidos-nif-preview/UPSTREAM.md);
- 加载顺序代码所链接的 `esplugin` 和 `libloadorder` crate,它们声明为 `GPL-3.0`。

二进制文件中的其他 Rust crate 保留各自的许可证(MIT、Apache-2.0、BSD 等)。发行版捆绑包在 `licenses/crates/` 中附带它们的
声明,并附有每个 crate 及其许可证的索引。

二进制文件还内嵌了八个 Microsoft 自己发布的 DirectX 可再发行 DLL(`d3dcompiler_47`、`d3dcompiler_43`、`d3dx9_43` 和
`d3dx11_43`,32 位和 64 位各一份),以 gzip 压缩存放(7.9 MB,而不是 17.9 MB)。当某个模组或工具需要它们时,Eidos 会
把它们解包到游戏的前缀里。它们仍受 Microsoft 可再发行条款约束;见其
[来源说明](../../../crates/eidos-gamefeatures/assets/PROVENANCE.md)。

发行版捆绑包还在 `runtimes/` 下带有 Microsoft 的 Visual C++ 2015-2022 安装程序、.NET 8 Desktop Runtime 安装程序和
.NET 10 运行时 zip,保持 Microsoft 发布时的样子。它们的条款在 `licenses/microsoft-runtimes/`
(`vc_redist.txt`、`dotnet.txt`)里。

### 致谢

- [ModOrganizer2](https://github.com/ModOrganizer2/modorganizer) 和
  [usvfs](https://github.com/ModOrganizer2/usvfs):Eidos 遵循它们的行为,它的 MO2 兼容性也
  对照它们的源码做过检查
- [LOOT](https://loot.github.io/):排序引擎,经由 libloot
- [Fluorine-Manager](https://github.com/SulfurNitride/Fluorine-Manager)、
  [Limo](https://github.com/limo-app/limo) 以及其他 Linux 管理器:
  [project/landscape.md](../../../docs/project/landscape.md)(英文)把 Eidos 与它们逐一比较
