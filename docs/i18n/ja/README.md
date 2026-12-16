<!-- eidos-i18n: source=README.md sha=38e5a9b2ca920843d915c64d86cd6b89d8719221 -->

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/brand/png/eidos-logo-1024.png">
  <img src="../../../assets/brand/png/eidos-logo-light-1024.png" alt="Eidos のロゴ: 横棒が途切れた E と、その隣の中空の菱形" width="280">
</picture>

# Eidos

ネイティブな Linux の MOD マネージャです。
Mod Organizer 2 と同じように動き、ゲームフォルダには一切書き込みません。

[![Latest release](https://img.shields.io/github/v/release/Project-Colony/Eidos?label=release&color=801f2c)](https://github.com/Project-Colony/Eidos/releases/latest)
[![CI](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-801f2c)](../../../LICENSE)
[![Platform: Linux](https://img.shields.io/badge/platform-linux-801f2c)](#インストール)
[![Colony app: system](https://img.shields.io/badge/Colony-system-801f2c)](https://github.com/Project-Colony/Colony)

[インストール](#インストール) | [Steam の起動オプション](#steam-の起動オプション) | [対応ゲーム](#対応ゲーム) | [ドキュメント](docs/README.md) | [翻訳](#翻訳) | [プライバシー](#プライバシー) | [リリース](https://github.com/Project-Colony/Eidos/releases)

</div>

Linux では、Mod Organizer 2 は Wine の上で動きます。Limo はゲームフォルダに
リンクを書き込み、Fluorine-Manager はシステム上のどのプログラムからも見える
MOD のビューをマウントします。Eidos は、起動ごとに MOD の統合ビューを組み立てる
ネイティブのプログラムです。ゲームのプロセスだけが見えるマウント名前空間の中の、
FUSE マウントです。ゲームフォルダには何もコピーされないので、クラッシュしても
片付けるものは残りません。Eidos には Skyrim、Fallout、Oblivion、Morrowind、
Starfield、Enderal のゲーム定義があり、Stellar Blade、Stardew Valley、
7 Days to Die、Crimson Desert の定義もあります。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/screenshots/main-window.png">
  <img src="../../../assets/screenshots/main-window-light.png" alt="Skyrim Special Edition のインスタンスを開いた Eidos のメインウィンドウ。左: 優先度順の MOD 一覧。Essentials、User Interface、Gameplay という色付きのセパレーターでまとめられ、一番下に Overwrite の行があります。右: ロード順を表示する Plugins タブ。各プラグインの MOD インデックスと Sort with LOOT ボタンがあります。" width="100%">
</picture>

> [!NOTE]
> 作者は Eidos 越しに Skyrim SE を毎日遊んでいます。SKSE、script extender の
> プリローダ、Creation Club、LOOT で並べ替えたロード順、プロファイルごとの
> セーブがそろった環境です。実際のプレイで実証済みのゲーム系列は、今のところ
> これだけです。ほかに Bethesda のゲーム 10 本とそれ以外の 4 本が組み込み済みで、
> テスターを必要としています([対応ゲーム](#対応ゲーム)を参照)。それらのゲーム
> での結果は [issue トラッカー](https://github.com/Project-Colony/Eidos/issues) に
> 書いてください。

## なぜ Eidos か

- 統合ビューは、ゲームのプロセスツリーだけが見えるプライベートなマウント名前空間
  の中にあります。ほかのプログラムは、二本目のゲームも含めて、本物のゲーム
  フォルダを見ます。ゲームが終了したり強制終了されたり、マシンの電源が落ちたり
  すると、名前空間はプロセスとともに消えます。
- プロファイルはそれぞれ自分の `modlist.txt`、`plugins.txt`、`loadorder.txt`、
  INI、セーブを持ち、`mods/` フォルダは全プロファイルで一つを共有します。
  起動時に、プロファイルのプラグインファイルとセーブフォルダがゲーム自身の
  パスへ bind-mount されるので、プロファイルを切り替えると、ロード順とセーブが
  一緒に切り替わります。
- Eidos は setuid のヘルパもシステムのデーモンもインストールせず、
  `sudo setcap` も `/etc/fuse.conf` の編集も必要としません。FUSE デーモンは
  あなたのユーザーで 1 回の起動の間だけ動き、ゲームとともに終了します。
- 実行のたびに、Eidos はロード順のスナップショットを保存します。クラッシュで
  `plugins.txt` が壊れたら、Diagnostics タブがそれをスナップショットと比べ、
  *Restore the pre-session order* で元の順序に戻せます。ゲームがすべての
  プラグインをオフにした `plugins.txt` を残した場合、Eidos はプロファイルの
  ロード順を保ち、その理由を表示します。
- *Test run* は、プロファイルの MOD ありで、MOD なしで、または選択した MOD の
  うち有効なものとそのマスターだけでゲームを起動します。その実行のセーブ、
  INI の変更、プラグインの状態、Overwrite の出力、ログは
  `<instance>/test-run/` に入り、ゲームが終了したらグループごとに残すか捨てるか
  を選べます。それ以外の書き込み(Wine のレジストリなど)はリダイレクトされません
  ([テスト実行](docs/guide/usage.md#テスト実行))。
- Eidos は読み取り専用の層をマウント時に一度だけ索引化するので、ファイルの
  検索は MOD フォルダごとの確認ではなく、ハッシュの引き一回で済みます。普通に
  遊んでいる実際の Skyrim SE のインスタンスでは、これでセーブの読み込みが約
  20 秒から 6-7 秒に、1 セッションのディレクトリ読み取りが 560 万回から
  33.5 万回に減りました
  ([internals/performance.md](../../../docs/internals/performance.md))。

### 他との比較

| | Eidos | Wine 上の MO2 | Fluorine-Manager | Limo / リンク配置型 |
|---|---|---|---|---|
| マネージャがネイティブに動く | はい | いいえ、Wine の中の Windows アプリ | はい(Qt 移植) | はい |
| ゲームディレクトリに触れない | はい、常に | はい | はい | いいえ、リンクが書き込まれる |
| 統合ビューが見える範囲 | ゲームだけ | ゲームだけ | システム全体 | 該当なし |
| クラッシュ後の後片付け | 不要 | 不要 | 残留マウントの復旧 | 手動で解除 |
| root MOD(ENB、プリローダ) | はい、ネイティブ | プラグインが必要 | プラグインが必要 | 一部 |
| 必要な権限 | なし | なし | `/etc/fuse.conf` の編集 | なし |

[project/landscape.md](../../../docs/project/landscape.md) には、Linux での
あらゆる方式を並べた、より長い表があります。

## Mod Organizer 2 と同じように動く

メインウィンドウは MO2 と同じ 2 ペイン構成です。左の MOD 一覧は優先度順で、
一覧の下にある MOD ほど、上の MOD とのファイル競合に勝ちます。一番下の
Overwrite の行は、そのすべてに勝ちます。ここには、ゲームやツールが統合ビュー
越しに書いたファイルが入ります。右のペインには、ロード順を表示する Plugins
タブと、Data、Conflicts、Overwrite、Archives、Saves、Downloads、Diagnostics
の各タブがあります。プロファイル、セパレーター、カテゴリ、初回起動ウィザードは
MO2 と同じように動きます。

Eidos は MO2 自身のファイルを読み書きするので、MO2 の環境はそのまま引き継げます:

- CLF3 や Jackify でインストールした Wabbajack のリスト、またはほかの MO2
  インスタンスは、Eidos のポータブルインスタンスとして開きます。Eidos はその
  `mods/` フォルダ、各 `profiles/<name>/modlist.txt`、プラグイン一覧を読み、
  `ModOrganizer.ini` はそのまま残します。
- Eidos は MOD の `meta.ini` をその場で編集し、変更しないキーは 1 バイトも
  変えずに残すので、MO2 から来たバージョン、Nexus の ID、カテゴリ、Endorse の
  状態は変わらずに戻ってきます。
- 隠したファイルには MO2 と同じ `.mohidden` の接尾辞が付き、カテゴリのカタログは
  MO2 の `categories.dat` と `nexuscatmap.dat` で、Nexus からのダウンロードには
  それぞれ MO2 形式の `.meta` ファイルが隣に置かれます。
- プロファイルメニューの *Import from MO2* は、MO2 のプロファイルの MOD の順序と
  ロード順を引き継ぎます(端末では `eidos import <game> <mo2-profile>`)。
  Executables ダイアログの *Import from ModOrganizer.ini* は、Wabbajack の
  リストや MO2 インスタンスのツールを追加します
  (`eidos tool <game> import-mo2 --write`)。`eidos export` は MO2 の CSV 形式で
  書き出します。

## 起動の流れ

```mermaid
flowchart TB
    accTitle: Eidos を通した起動の仕組み
    accDescr: ストアが eidos-gui を起動し、eidos-gui が eidos play を実行します。eidos play はプライベートなマウント名前空間を作り、その中でゲームの Data パスに、Overwrite、MOD、ゲーム自身の Data フォルダからなる FUSE のユニオンを置きます。ゲームは統合ビューを読み、書き込みは Overwrite に入ります。ほかのプログラムには本物のゲームフォルダだけが見え、そこには何も書き込まれません。

    STORE["Steam、Heroic または Legendary<br/>eidos-gui %command% またはラッパー"]
    GUI["eidos-gui<br/>ウィンドウ、何もマウントしない"]
    CLI["eidos play<br/>マウントし、ゲームを実行し、アンマウントする"]

    subgraph NS["プライベートなマウント名前空間、起動ごとに一つ"]
        subgraph STACK["Data のユニオン、上の層から順に"]
            OW["Overwrite<br/>書き込み可能な層"]
            MODS["有効な MOD<br/>優先度順、一番上が勝つ"]
            BASE["ゲームの Data<br/>一番下の層"]
        end
        VIEW["統合ビュー<br/>FUSE、ゲーム自身の Data パスに"]
        GAME["Proton とゲーム"]
    end

    DISK[("ディスク上のゲームフォルダ<br/>書き込まれない")]
    OTHER["ほかのプログラム<br/>ファイルマネージャ、バックアップ、二本目のゲーム"]

    STORE --> GUI
    GUI -->|Run| CLI
    CLI -->|作成| NS
    OW ~~~ MODS ~~~ BASE
    STACK --> VIEW
    VIEW -->|提供| GAME
    GAME -.->|新規と変更のファイル| OW
    DISK -.->|bind mount| BASE
    OTHER -->|これだけを見る| DISK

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

えんじ色の箱は Eidos の部品です。銅色の枠の Overwrite が、唯一の書き込み可能な
層です。

1. ストアがゲームのコマンドで `eidos-gui` を起動します。Steam ならゲームの起動
   オプションから、Heroic や Legendary ならゲームのラッパーに設定した Eidos
   からです。この時点では何もマウントされていません。
2. *Run* が `eidos play` を起動し、`eidos play` がプライベートなマウント名前空間
   を作ります。
3. その中で `eidos play` は、ゲームの本物の Data フォルダを一番下の層として
   インスタンスへ bind-mount し、統合ビューをゲーム自身の Data パスにマウント
   します。Data フォルダの上に有効な MOD が優先度順に重なり、一番上に唯一の
   書き込み可能な層として Overwrite が来ます。
4. プロファイルのセーブとプラグインファイルは、ゲームのパスへ bind-mount され
   ます。root MOD が必要とするときは、2 つ目のユニオンがゲームのルートを覆います。
5. Proton とゲームは、ストアが渡したコマンドから名前空間の中で起動します。
   Eidos が自分で Proton を使ってゲームを起動することはありません。ゲームが
   終了すると、名前空間とそのマウントも一緒に消えます。

[internals/architecture.md](../../../docs/internals/architecture.md) で、設計と
FUSE を使う理由を説明しています。

## できること

<table>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/conflicts-pane.png" width="100%" alt="Conflicts タブ: 競合している 7 つの MOD と、それぞれが競合ファイルのうちいくつに勝っているか。続いて選択中の MOD、Skyrim 202X の競合しているテクスチャファイル 8 個。それぞれに、勝っているか、Cathedral Landscapes または Majestic Mountains に負けているかが示されています。そしてアーカイブのメンバーの競合 1 件とその勝者"><br><sub>Conflicts: 競合している各ファイルと、それに勝つ MOD</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/executables-dialog.png" width="100%" alt="DynDOLOD を選択した Executables ダイアログ: パス、前提条件(Eidos 同梱の DLL 3 つと、見つからない .NET 10)、Overwrite のままの Capture output into、そして Pin to top、Hide from picker、Desktop shortcut の各ボタン"><br><sub>Executables: ツールの前提条件と出力の行き先</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/data-pane.png" width="100%" alt="Data タブ: 統合された Data フォルダのツリー。各フォルダとファイルを提供している MOD または Overwrite と、各行の Reveal、View、Hide ボタン"><br><sub>Data: ツリー表示の統合ビューと、各ファイルの出所の MOD</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/diagnostics-pane.png" width="100%" alt="問題が見つからなかった Diagnostics タブ: Freeze this version ボタンのあるゲームファイル、ウィンドウサイズ、FUSE パススルー、レコード上限を確認できなかった 9 個のプラグイン、マスター、Overwrite に残った生成ファイル、Rebuild prefix ボタンのある Proton のバージョン、どのプラグインも読み込まないアーカイブ、読み込まれた script extender のプラグイン 8 個、それぞれのカード"><br><sub>Diagnostics: 実行の前と後に確認する項目</sub></td>
  </tr>
  <tr>
    <td colspan="2" valign="top"><img src="../../../assets/screenshots/fomod-installer-top.jpg" width="100%" alt="2 ステップ中 1 ステップ目の FOMOD インストーラー: 1K、2K、4K テクスチャの選択、任意の追加 2 つ、選択中の項目のプレビュー画像とその説明"><br><sub>項目の画像と説明が出る FOMOD インストーラー</sub></td>
  </tr>
</table>

### MOD とプラグイン

- Eidos は、単純なアーカイブ、FOMOD ウィザード、Wrye Bash の BAIN パッケージ、
  対応する OBMM スクリプトを含む OMOD コンテナをインストールし、それ以外は手動
  のピッカーで扱います。FOMOD の MOD を再インストールまたは更新すると、前回の
  インストール時の回答が入った状態でウィザードが開きます。
- root MOD(script extender のプリローダ、ENB、Engine Fixes)は、Root Builder
  プラグインなしで動きます。
- ロード順には、LOOT による並べ替え、ゲームが計算するとおりの MOD インデックス、
  マスター欠落の警告が組み込まれており、DLC と Creation Club の内容は管理外の
  行として表示されます。LOOT が dirty と示したプラグインは、xEdit の
  QuickAutoClean で、その場ではなく `Cleaned plugins` MOD の中にクリーニング
  されます。
- Ctrl+Z と Ctrl+Shift+Z で、MOD 一覧とロード順の変更を取り消し、やり直せます。
  Skyrim と Fallout 4 のセーブでは、プロファイルの新しい方から 3 つのセーブの
  どれかが使う MOD を無効化または削除するとき、先に確認が出てプラグイン名が
  示されます。

MOD 一覧の列、フィルター、マウス操作は [usage.md](docs/guide/usage.md#mod-一覧)
に、ウィンドウの各タブは [タブ](docs/guide/usage.md#タブ) にあります。

### インスタンスとプロファイル

- インスタンスはグローバルで `~/.local/share/Colony/Eidos/instances/` の下に
  置かれるか、ポータブルです。ポータブルなら、MO2 のポータブルインスタンスと
  同じく、好きな場所に置いて移動できる自己完結したフォルダです。ウィンドウ、
  Steam からの起動、すべての CLI コマンドは最後に使ったインスタンスを使い、
  どのコマンドもゲーム ID の代わりにインスタンスのフォルダを取れます
  ([usage.md](docs/guide/usage.md#インスタンス-グローバルとポータブル))。
- セーブはプロファイルに属します。Skyrim と Fallout 4 のセーブでは、Eidos が
  各セーブを現在のプラグインと比べ、セーブが必要とするものを有効にするボタンを
  出します。セッションのたびに、新しいセーブは Steam Cloud 用にプレフィックスへ
  コピーし戻されます。
- インスタンスは、ゲームフォルダのコピーからゲームを動かせます。Wabbajack の
  リスト自身のコピーか、*Freeze this version* が作るコピーです。これで
  ストアの更新が、ゲームが動かすファイルを変えることはなくなります
  ([usage.md](docs/guide/usage.md#ゲームファイル-ストアのインストールかコピーか))。
- プロファイルは、そのゲームとツールの実行に対する起動変数とラッパーを持てます。
  *Backups* は MOD 一覧、ロード順、INI の復元ポイントを保持します。
  `eidos sessions` は記録された実行を一覧し、一つを現在の状態と比べます。
- Eidos 1.18.4 以前は、ファイルを `~/.config/eidos/`、`~/.local/share/eidos/`、
  `~/.local/state/` に置いていました。新しいバージョンの最初の起動で、それらは
  [プライバシー](#プライバシー) に挙げた Colony のフォルダへ移されます
  ([internals/paths.md](../../../docs/internals/paths.md#moving-off-the-old-layout))。

### Nexus

- ブラウザで Nexus にサインインすると、Eidos はサイトの Mod Manager Download の
  リンクを受け取り、更新を確認し、作者を表示できます。
  `eidos nxm --register`(`install.sh` が代わりに実行します)で、Eidos が
  `nxm://` のハンドラになります。
- 更新は、作者が Nexus に設定した後継ファイルの連鎖をたどり、MOD のフォルダを
  新しいファイルで置き換えます。古いもののバックアップも提案されます。MOD は
  優先度と有効状態を保ち、インストール時に保存した FOMOD の回答が再生されます。
- コレクションは、そのレシピから、再開できる進捗と、Eidos が対応していない手順の
  レポートとともにインストールされます。無料アカウントでは、Eidos が足りない
  必須ファイルの Nexus ページを順に開き、あなたがページのダウンロードボタンを
  押します
  ([usage.md](docs/guide/usage.md#nexus-のコレクションをインストールする))。
- *Offline mode*(Preferences, Nexus)は、Nexus へのアクセスと 1 日 1 回の
  リリース確認を止めます。

### ツール

- xEdit、BodySlide、DynDOLOD などの MOD ツールは、ゲームの Wine プレフィックス
  (Steam の Proton プレフィックス、または Heroic が用意したもの)の中で、統合
  ビュー越しに動きます。ツールが書いたものは Overwrite に入り、*Create mod...*
  でそれを新しい MOD に移せます。
- Skyrim SE では、Eidos は SSEEdit、SSEEdit QuickAutoClean、PGPatcher、Pandora、
  Nemesis、FNIS、BodySlide、DynDOLOD、TexGen、xLODGen、Synthesis、BethINI Pie
  を、ゲームフォルダ、MOD の中、またはゲームの隣に置いたツールフォルダから
  見つけ、それぞれに必要なランタイムを用意します。ほかのゲームには、それぞれの
  一覧があります。
- ツールの前提条件をインストールするまで、何もダウンロードされません。リリース
  バンドルには、Microsoft の Visual C++ 2015-2022 と .NET 8 Desktop Runtime の
  インストーラー、そして .NET 10 ランタイムが入っています。バンドルがない場合、
  Eidos は同じファイルを Microsoft からダウンロードし、どれも Eidos に組み込まれた
  SHA-256 と照合します。

各ツールのセットアップ、ランタイム、出力は [guide/tools.md](docs/guide/tools.md)
にあります。

### Diagnostics

Diagnostics タブは、欠落したマスター、どのプラグインも読み込まないアーカイブ、
MOD 一覧のずれ、壊れたロード順を一覧し、実行後には script extender のログが
読み込み済みとするプラグインも一覧します。ほかのカードは、ゲームのバージョンに
対する script extender、Steam の起動オプション、Proton のバージョン、DLSS 用の
`PROTON_ENABLE_NVAPI`、`enblocal.ini`、`vm.max_map_count`、直近のセッションの
クラッシュログを確認します。全カードの一覧は
[troubleshooting.md](docs/guide/troubleshooting.md#health-カード) にあります。

*Find the mod behind a problem* は、容疑者の半分ずつで Test run を繰り返すので、
容疑者が 200 個なら実行は約 8 回です
([usage.md](docs/guide/usage.md#問題の原因になっている-mod-を見つける))。
`eidos check <instance> [--json]` はウィンドウを要しないチェックを実行し、問題が
あれば 1 で終了します。*Copy report* は、ホームフォルダを `~`、ユーザー名を
`<user>` と書き換えたレポートをコピーします。Data タブの *Save tree* は、各
ファイルの出所を添えた統合 Data ツリーを、同じ伏せ字処理をして書き出します。

## 対応ゲーム

| ゲーム | 状況 | 備考 |
|---|---|---|
| Skyrim Special Edition と Anniversary Edition | 毎日プレイ中 | SKSE、プリローダ、Creation Club、LOOT |
| Fallout 4 | 端から端まで組み込み済み、テスター募集 | F4SE の自動入れ替え、アーカイブ無効化、アスタリスク形式のロード順、LOOT、`.fos` のセーブ([guide/fallout4.md](docs/guide/fallout4.md)) |
| Skyrim LE、Skyrim VR、Enderal SE、Fallout 4 VR、Starfield | 組み込み済み、テスター募集 | |
| Fallout 3、Fallout NV、Oblivion、Morrowind | 組み込み済み、テスター募集 | ゲームはファイルの日付でプラグインを並べます。Eidos は日付をマウント内でだけ設定し、順序はプロファイルごとに一つです |
| Stellar Blade | 組み込み済み、テスター募集 | `~mods` の Unreal `.pak` MOD |
| Stardew Valley | 組み込み済み、テスター募集 | SMAPI の MOD。SMAPI は別途インストール。Proton 上の Windows 版のみ |
| 7 Days to Die | 組み込み済み、テスター募集 | ゲームの隣の `Mods/` フォルダ |
| Crimson Desert | 組み込み済み、テスター募集 | コード MOD のみ(`bin64` の ASI、ReShade、ローダー DLL)。PAZ のデータ MOD は未対応 |

ゲームは TOML ファイル一つで、自分のものを再ビルドなしで
`~/.config/Colony/Eidos/games/` に置けます
([internals/adding-games.md](../../../docs/internals/adding-games.md))。

## インストール

必要なもの:

- x86_64 Linux。リリースのバイナリには glibc 2.39 以降が必要です。
- FUSE 3: `PATH` 上の `fusermount3` と、あなたのユーザーが開ける `/dev/fuse`。
- MOD アーカイブ用の 7-Zip のバイナリ(`7z`、`7zz`、`7za` のいずれか)。
- ストアが一度起動して Wine プレフィックスができている Proton のゲーム。Eidos は
  [対応ゲーム](#対応ゲーム) にあるすべてのゲームの Steam 版を検出します。Heroic
  や Legendary で動く、Skyrim SE の GOG 版と Epic 版、Fallout 3 と
  Fallout: New Vegas の Epic 版、Stardew Valley の GOG 版も検出します。
- 非特権のユーザー名前空間。カーネルの設定がそれを妨げている場合
  (`kernel.unprivileged_userns_clone=0`、`user.max_user_namespaces=0`、または
  AppArmor の `kernel.apparmor_restrict_unprivileged_userns=1`)、起動時のエラー
  がその設定名を示し、それを変える `sudo sysctl` コマンドを出します。

手順:

1. Colony から Eidos をインストールするか、
   [最新リリース](https://github.com/Project-Colony/Eidos/releases/latest)から
   `eidos-linux-bundle.tar.gz` をダウンロードして展開し、`./install.sh` を実行
   します([バイナリを直接ダウンロード](#バイナリを直接ダウンロード)を参照)。
2. Steam でゲームを右クリックして Properties を開き、Launch Options に、下の表の
   とおり Eidos の絶対パスと `%command%` を設定します。
3. Play を押します。Eidos はそのゲームのインスタンスで開きます。MOD を
   インストールし、LOOT で並べ替えたら、*Run* を押して統合ビュー越しにゲームを
   起動します。

| 構成 | 起動オプションまたはラッパー | ガイド |
|---|---|---|
| Colony | `~/.local/share/Colony/apps/Eidos/eidos-linux %command%` | [Colony 経由](docs/guide/install.md#colony-経由) |
| リリースバンドル | `~/.local/bin/eidos-gui %command%`。`./install.sh --system` の後なら `/usr/local/bin/eidos-gui %command%` | [リリースバンドル](docs/guide/install.md#リリースバンドル) |
| Arch のパッケージ | `/usr/bin/eidos-gui %command%` | [Arch](docs/guide/install.md#arch) |
| `just install` でソースからビルド | `~/.local/bin/eidos-gui %command%` | [ソースから](docs/guide/install.md#ソースから) |
| Heroic(上記の GOG 版と Epic 版) | Heroic のゲーム設定で、実行ファイルに `eidos-gui`(または `eidos-linux`)の絶対パスを指定した、引数なしのラッパー | [ゲームの起動](docs/guide/usage.md#ゲームの起動) |
| Legendary 単体 | `~/.config/legendary/config.ini` のゲームの `[<app>]` セクション、または `[default]` の下に、`wrapper =` と `eidos-gui`(または `eidos-linux`)の絶対パス | [ゲームの起動](docs/guide/usage.md#ゲームの起動) |

### Colony 経由(推奨)

[Colony](https://github.com/Project-Colony/Colony) で Eidos を検索して
インストールします。更新はランチャー経由で届きます。Colony が入れるのは
`eidos-linux` というファイル一つです。ウィンドウであり、`eidos` という名前の
リンク経由で呼べば `eidos` コマンドラインにもなります。このファイルには、NIF
モデルプレビューのヘルパーも、リリースバンドルにある Microsoft のランタイムも
入っていません。ヘルパーがないとプレビューのペインにはお知らせが出るだけで、
ほかはすべて動きます。また Eidos は、ツールの前提条件をインストールするときに
Microsoft からランタイムをダウンロードします。`eidos` のリンクと Nexus の
ダウンロードハンドラについては [install.md](docs/guide/install.md#colony-経由)
で説明しています。

### Arch Linux

Eidos は AUR にはありません。このリポジトリのクローンから、PKGBUILD が現在の
`main` を `eidos-git` パッケージとしてビルドします:

```bash
cd packaging && makepkg -si
```

`eidos`、`eidos-gui`、`eidos-nif-preview`、`eidos-fuse`、`eidos-launch` を
`/usr/bin` にインストールし、システム全体の `nxm://` ハンドラ、デスクトップ
エントリ、アイコンも入れます。依存先は `fuse3`、`7zip`、`xdg-utils` です。
`runtimes/` フォルダは含まれないので、Microsoft のランタイムはツールが必要と
するときにダウンロードされます。更新するには、もう一度 `makepkg -si` を実行
します。

### バイナリを直接ダウンロード

[最新リリース](https://github.com/Project-Colony/Eidos/releases/latest)からアセットを取得します:

| アセット | 中身 |
|---|---|
| `eidos-linux` | Colony がインストールするのと同じ、プログラム全体が入った 1 ファイル |
| `eidos-linux-bundle.tar.gz` | `eidos`、`eidos-gui`、NIF プレビューのヘルパー、Visual C++ 2015-2022 と .NET 8 Desktop Runtime のインストーラー、.NET 10 ランタイム、アイコン、ライセンス表示、そしてデスクトップエントリと Nexus ダウンロードハンドラを登録するインストーラー |

ダウンロードは、[コード署名ポリシー](#コード署名ポリシー)に示すとおり先に検証して
から:

```bash
tar xzf eidos-linux-bundle.tar.gz
cd eidos-linux-bundle
./install.sh
```

インストーラーは sudo なしでバイナリを `~/.local/bin` に置き、バンドルの
`runtimes/` を `~/.local/share/Colony/Eidos/runtimes` にコピーします。
オプション(`--system`、`--bindir DIR`、`--from DIR`、実験的な FUSE パススルー
用の `--cap`)は [install.md](docs/guide/install.md#リリースバンドル) にあります。

Eidos は自分自身を更新しません。更新するには、新しいバンドルの `install.sh` を
実行します(ほかの方法は [更新](docs/guide/install.md#更新) に)。より新しい
リリースが出ると、メニューバーの Help の後ろにリリースノートへのリンクが出ます。
Eidos がいつ確認するかは、[プライバシー](#プライバシー) の「リリース確認」の行に
書いてあります。

### ソースからビルドする

```bash
git clone https://github.com/Project-Colony/Eidos && cd Eidos
just build
just install
```

Rust 1.100 以降、それに `just`、CMake 3.20 以降、NIF プレビューのヘルパー用の
C++17 コンパイラが必要です。`just build` はリリースプロファイル(codegen unit 1
と fat LTO)を使い、`just profile=dev build` はもっと速くコンパイルします。
ビルド時間、バイナリのサイズ、`just` を使わないコマンドは
[install.md](docs/guide/install.md#ソースから) にあります。

### Steam の起動オプション

Eidos はゲームの起動コマンドとして動きます。だからこそゲームが始まる前に
マウントできます。たいていの構成に必要なのはこの 1 行だけです:

```
~/.local/bin/eidos-gui %command%
```

> [!IMPORTANT]
> Steam は `PATH` を読みません。[インストール](#インストール) の表にあるとおり、
> インストール先の絶対パスを書いてください。Colony からの場合は
> `~/.local/share/Colony/apps/Eidos/eidos-linux` です。

Play を押す代わりに自分で Eidos を開いた場合、*Run* はゲームをストアに渡します。
`steam -applaunch <appid>` を実行するか、`heroic://launch` のリンクを開くか、
`legendary launch <app>` を実行します。ストアは起動オプションかラッパーを適用
して Eidos をもう一度起動するので、そのウィンドウで *Run* を押します。ストア側の
設定がないと、*Run* は何も起動せず、どの設定を追加すればよいかを表示します。
*Start the game at once when a store opens Eidos*(Preferences。既定ではオフ)を
オンにすると、Eidos は Diagnostics のチェックを実行し、対処が必要なものがなければ、
ウィンドウを出さずにゲームを起動します。

環境変数はこの行の前に置きます。組み合わせて使えます。

| やりたいこと | 行の前に付けるもの |
|---|---|
| Community Shaders で DLSS | `PROTON_ENABLE_NVAPI=1`。これがないと DLSS は起動せず、エラーも出ません。全体のチェックリストは [guide/graphics.md](docs/guide/graphics.md) |
| 画面に FPS カウンタ | `DXVK_HUD=fps` |
| MOD なしでドライバ側のフレーム補間(RTX 40/50) | `NVPRESENT_ENABLE_SMOOTH_MOTION=1`。Community Shaders 自身のフレーム生成とは併用しないこと |
| バグ報告用の詳細ログ | `EIDOS_LOG=debug`(セッションログは `~/.local/share/Colony/Eidos/logs/` に入ります) |
| この起動を 1 つのポータブルインスタンスに固定 | `EIDOS_INSTANCE=/path/to/folder`。これがなければ、Eidos は最後に使ったインスタンスで開きます |
| *Start the game at once* がオンのとき、1 回の起動だけウィンドウを出す | `EIDOS_WINDOW=1` |

DLSS とフレーム生成を使う Community Shaders では、行は次のようになります:

```
PROTON_ENABLE_NVAPI=1 ~/.local/bin/eidos-gui %command%
```

同じ変数は、代わりにプロファイルの起動変数に置くこともできます。そうすると
プロファイルごとに保たれ、ツールの実行にも適用されます
([usage.md](docs/guide/usage.md#プロファイルごとの変数とラッパー))。マウントの
デバッグ用スイッチ(`EIDOS_FUSE_STATS`、`EIDOS_FUSE_THREADS`、
`EIDOS_FUSE_TRACE`、キャッシュと索引の切り分けトグル)は
[troubleshooting.md](docs/guide/troubleshooting.md#vfs-を診断する) に、
`EIDOS_FUSE_PASSTHROUGH` については
[なぜパススルーは既定で無効なのか](docs/guide/troubleshooting.md#なぜパススルーは既定で無効なのか)
にあります。

## ドキュメント

すべては [docs/](../../../docs/) にあり、読む人ごとに
[docs/README.md](docs/README.md) で索引されています。多くの人が必要とする
ページ:

| ドキュメント | 内容 |
|---|---|
| [guide/install.md](docs/guide/install.md) | Eidos をマシンに入れ、Steam をそこへ向ける |
| [guide/usage.md](docs/guide/usage.md) | CLI と GUI、最初から最後まで |
| [guide/tools.md](docs/guide/tools.md) | xEdit、BodySlide、DynDOLOD: 追加の仕方と、名前で選ばれるランタイム |
| [guide/fallout4.md](docs/guide/fallout4.md) | Fallout 4: 起動の小細工が要らない理由、バージョンのブランチ、NVIDIA での武器の破片によるクラッシュ |
| [guide/graphics.md](docs/guide/graphics.md) | Community Shaders、DLSS、フレーム生成: 起動オプションと、エラーなしでそれらを止めてしまう設定 |
| [guide/troubleshooting.md](docs/guide/troubleshooting.md) | 何かがおかしいとき: スイッチ、カウンタ、既知の問題 |

セキュリティ方針と脆弱性の報告方法は [SECURITY.md](../../../SECURITY.md) に
あります。

## 翻訳

プレイヤーが必要とするページは 15 の言語に翻訳されています。英語が基準で、
翻訳が食い違うときは英語のファイルが正しいものです。

[Français](../fr/README.md) | [Русский](../ru/README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | [Português (BR)](../pt-BR/README.md) | [简体中文](../zh-CN/README.md) | [Polski](../pl/README.md) | [Italiano](../it/README.md) | [Українська](../uk/README.md) | [日本語](README.md) | [繁體中文](../zh-TW/README.md) | [Čeština](../cs/README.md) | [한국어](../ko/README.md) | [Türkçe](../tr/README.md) | [Nederlands](../nl/README.md)

それ以外は英語です: `docs/internals/`、`docs/project/`、`CHANGELOG.md`、
`SECURITY.md`。各翻訳は元にした英語ファイルのハッシュを持ち、古くなった翻訳が
更新されて刻印し直されるまで CI は失敗します
([internals/contributing.md](../../../docs/internals/contributing.md#build-and-test))。

## コード署名ポリシー

リリースのアセットはすべて、開発者のマシンではなく CI の中で、Project Colony
という組織によって署名されます。リリースページでは各アセットの隣に次のものが
あります:

| ファイル | 中身 |
|---|---|
| `<asset>.sig` | 組織のリリース鍵で作った、アセットに対する ed25519 署名 |
| `<asset>.meta` | アセットを、そのファイル名、sha256、リリースのバージョンに結びつける三行 |
| `<asset>.meta.sig` | `.meta` に対する ed25519 署名 |

秘密鍵は組織のシークレットで、共有の
[sign-and-publish ワークフロー](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/.github/workflows/sign-and-publish.yml)
が、何もビルドしないジョブの中でだけ使います。Eidos をコンパイルするジョブが
それを目にすることはありません。Colony は Eidos をインストールまたは更新する前に
三つのファイルすべてを検証し、インストール済みのものより古いリリースは拒否します。
ダウンロードを自分で検証するには、OpenSSL 3 で次のようにします(どのアセットにも
同じコマンドが使えます):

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

リリースのビルド、署名、公開の方法:
[design/releases.md](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/design/releases.md#5-signing)。

## プライバシー

Eidos はテレメトリも、利用状況の分析も、クラッシュレポートも送りません。この表に
あるサーバ以外には接続せず、それも表に書かれた操作のときだけです。Offline モード
(Preferences, Nexus)は、Nexus へのあらゆる接続と 1 日 1 回のリリース確認を止めます。

| データ | 保存か送信か | 場所と理由 |
|---|---|---|
| 環境設定、インスタンスの一覧、ゲームの定義と拡張のマニフェスト | 保存 | `~/.config/Colony/Eidos/` |
| インスタンス、ツールのランタイム、セッションログ | 保存 | `~/.local/share/Colony/Eidos/`、またはポータブルインスタンス用に選んだフォルダ |
| LOOT のマスターリスト | 保存 | `~/.cache/Colony/Eidos/loot/` |
| リリース確認 | 送信 | 起動時に、1 日 1 回まで、`api.github.com/repos/Project-Colony/Eidos/releases/latest` への 1 回のリクエスト。Eidos が読むのはリリースタグだけで、何もダウンロードしません。既定でオンで、Preferences で切れます。Offline モードでは行われず、`/usr/local` 以外の `/usr` 以下にインストールされたコピー(パッケージマネージャーが更新するもの)でも行われません。[GitHub のプライバシーステートメント](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Nexus へのサインイン | 送信 | サインインするとブラウザで `users.nexusmods.com` が開き、その結果は、Eidos がそのサインインのためだけに `127.0.0.1` で開くリスナーへ返されます。Eidos はそれを `users.nexusmods.com/oauth/token` でトークンと交換し、Nexus がトークンの署名に使う公開鍵を取得します。[Nexus Mods のプライバシーポリシー](https://help.nexusmods.com/article/20-privacy-policy) |
| Nexus の認証情報 | 保存 | アクセストークンとリフレッシュトークンを、モード 0600 の `~/.config/Colony/Eidos/nexus.ini` に。以前の Eidos がそこに書いた `api_key=` の行は残されますが、読まれることはありません。削除してもかまいません。 |
| Nexus へのリクエスト | 送信 | Nexus の機能を使うときに `api.nexusmods.com` へ: アカウント名とプレミアムの状態、MOD とファイルの詳細、更新確認、コレクション、ダウンロードリンク。Endorse と Track した MOD は更新確認のたびに読まれ、Endorse や Track を押したときに書き込まれます。MOD の要件、説明、変更履歴、コレクションの検索は `api.nexusmods.com/v2/graphql` へ行きます。どのリクエストもアクセストークンを伴い、Eidos とそのバージョンを名乗ります。 |
| Nexus からのダウンロード | 送信 | 要求したファイルを、ダウンロードリンクが示す Nexus の CDN ホストから取得し、インスタンスのダウンロードフォルダに、それぞれの隣に MO2 形式の `.meta` を添えて保存します。 |
| `nxm://` リンク | 保存 | `eidos nxm --register`(`install.sh` が代わりに実行します)が `~/.local/share/applications/eidos-nxm.desktop` を書き、`xdg-mime` でそれを `nxm://` のハンドラにします。これでサイトの Mod Manager Download ボタンがリンクを Eidos に渡します。Arch のパッケージは同じエントリをシステム全体にインストールします。 |
| LOOT のマスターリスト | 送信 | `raw.githubusercontent.com/loot/...` から、そのゲームで初めて LOOT の並べ替えをするときと、更新を求めたときに。あなたのものは何も送られません。[GitHub のプライバシーステートメント](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| ツールのランタイム | 送信 | ツールの前提条件をインストールするときだけ、それもリリースバンドルが同梱していなかったものだけ(単体の `eidos-linux` ファイルとソースからのビルドは何も同梱しません): `builds.dotnet.microsoft.com` からの .NET 10 ランタイムと、`download.visualstudio.microsoft.com` からの Visual C++ と .NET 8 のインストーラー(どれも Eidos に組み込まれた SHA-256 と一致しなければ拒否されます)、常に `builds.dotnet.microsoft.com` からの .NET 10 SDK(同じ方法で検証されます)、そしてほかの前提条件(.NET Framework 4.8、XACT、.NET 6 と 7)のための `winetricks`。これはインストールするものを、Microsoft や winetricks が使うほかのホストからダウンロードします。[Microsoft のプライバシーに関する声明](https://www.microsoft.com/en-us/privacy/privacystatement) |
| セッションログ | 保存 | `~/.local/share/Colony/Eidos/logs/`、モード 0600。インスタンスごとに 10 セッション、30 日で掃除されます。ホームフォルダは `~`、ユーザー名は `<user>` と書かれるので、ログはそのまま issue に貼れます。あなたが送らない限り、マシンの外へ出ることはありません。 |
| 実行記録 | 保存 | `<instance>/logs/sessions/`: ゲームやツールの実行ごとに、プロファイル、有効な MOD とそのバージョンおよび Nexus のファイル ID、プラグインの順序、各プロファイル INI のチェックサム、ゲームと Eidos のバージョン、終了コード、その実行が作ったセーブ。新しい 50 件が保たれ、`eidos sessions` が読み、`eidos pack` は含めません。あなたのマシンの外には出ません。 |
| 更新レポート | 保存 | `<instance>/logs/updates/<mod>.json`: 直近の更新や Replace がその MOD のフォルダで何を変えたか。`eidos pack` は含めません。 |
| ショートカット | 保存 | `install.sh` が `eidos.desktop` とそのアイコンを `~/.local/share` の下に書きます。自分で作ったツールやプロファイルのショートカットは `~/.local/share/applications` に入ります。 |
| デスクトップ通知 | どちらでもない | 既定ではオフ。オンにすると、D-Bus(`org.freedesktop.Notifications`)経由でデスクトップの通知サービスへ渡され、終わったジョブの名前が書かれます。 |
| 開いたリンク | どちらでもない | MOD のページなどのリンクは、`xdg-open` を通じてあなた自身のブラウザで開きます。 |
| 拡張 | どちらでもない | インストールした[拡張](docs/guide/extensions.md)は、あなたのマシン上で独立したプログラムとして動きます。それが何をするかは、この表の対象外です。 |

## ライセンス

Eidos のオリジナルコードは GPL-3.0-or-later です。[LICENSE](../../../LICENSE) を
参照してください。次の部分は「or later」の選択肢のない GPL-3.0 です:

- `eidos-install` 内の OMOD スクリプト移植コード。
  [元の作者へのクレジット](../../../crates/eidos-install/src/install/omod/known_handlers/UPSTREAM.md)を参照;
- 同梱の nifly ライブラリの上に作られた `eidos-nif-preview` ヘルパー。
  [各コンポーネントのライセンスとクレジット](../../../crates/eidos-nif-preview/UPSTREAM.md)を参照;
- ロード順のコードがリンクする `esplugin` と `libloadorder` の各クレート。
  これらは `GPL-3.0` を宣言しています。

バイナリに含まれるその他の Rust クレートは、それぞれのライセンス(MIT、
Apache-2.0、BSD など)を保ちます。リリースバンドルは、すべてのクレートとその
ライセンスの索引とともに、それらの告知を `licenses/crates/` に収めています。

バイナリにはさらに、Microsoft 自身の DirectX 再頒布可能 DLL が八つ
(`d3dcompiler_47`、`d3dcompiler_43`、`d3dx9_43`、`d3dx11_43` の 32 ビット版と
64 ビット版)埋め込まれており、gzip 圧縮で保存されています(17.9 MB のところ
7.9 MB)。MOD やツールが必要とするときに、Eidos がそれらをゲームのプレフィックス
へ展開します。これらは Microsoft の再頒布条件のもとにあります。
[入手元の記録](../../../crates/eidos-gamefeatures/assets/PROVENANCE.md)を参照してください。

リリースバンドルには、`runtimes/` の下に、Microsoft が公開しているままの Visual C++
2015-2022 のインストーラー、.NET 8 Desktop Runtime のインストーラー、.NET 10 ランタイム
の zip も入っています。その条件は `licenses/microsoft-runtimes/`(`vc_redist.txt`、
`dotnet.txt`)にあります。

### クレジット

- [ModOrganizer2](https://github.com/ModOrganizer2/modorganizer) と
  [usvfs](https://github.com/ModOrganizer2/usvfs): Eidos はその動作に従い、
  MO2 との互換性はそのソースと照らし合わせて確認しました
- [LOOT](https://loot.github.io/): 並べ替えのエンジン、libloot 経由
- [Fluorine-Manager](https://github.com/SulfurNitride/Fluorine-Manager)、
  [Limo](https://github.com/limo-app/limo) をはじめとする Linux のマネージャ:
  [project/landscape.md](../../../docs/project/landscape.md) で Eidos をそれぞれと
  比較しています
