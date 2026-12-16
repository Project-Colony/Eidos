<!-- eidos-i18n: source=README.md sha=38e5a9b2ca920843d915c64d86cd6b89d8719221 -->

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/brand/png/eidos-logo-1024.png">
  <img src="../../../assets/brand/png/eidos-logo-light-1024.png" alt="Логотип Eidos: літера E з розірваними перекладинами поруч із порожнистим ромбом" width="280">
</picture>

# Eidos

Нативний менеджер модів під Linux, який працює як Mod
Organizer 2 і ніколи нічого не пише в теку вашої гри.

[![Latest release](https://img.shields.io/github/v/release/Project-Colony/Eidos?label=release&color=801f2c)](https://github.com/Project-Colony/Eidos/releases/latest)
[![CI](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-801f2c)](../../../LICENSE)
[![Platform: Linux](https://img.shields.io/badge/platform-linux-801f2c)](#встановлення)
[![Colony app: system](https://img.shields.io/badge/Colony-system-801f2c)](https://github.com/Project-Colony/Colony)

[Встановлення](#встановлення) | [Параметри запуску Steam](#параметри-запуску-steam) | [Підтримувані ігри](#підтримувані-ігри) | [Документація](docs/README.md) | [Переклади](#переклади) | [Конфіденційність](#конфіденційність) | [Випуски](https://github.com/Project-Colony/Eidos/releases)

</div>

Під Linux Mod Organizer 2 працює через Wine. Limo пише посилання в теку гри, а
Fluorine-Manager монтує вигляд ваших модів, який бачить кожна програма в
системі. Eidos - нативна програма, що при кожному запуску будує об'єднаний
вигляд ваших модів: монтування FUSE всередині mount namespace, який бачать лише
процеси гри. Нічого не копіюється в теку гри, тож після збою нема чого
прибирати. Eidos має визначення ігор для Skyrim, Fallout, Oblivion, Morrowind,
Starfield і Enderal, а також для Stellar Blade, Stardew Valley, 7 Days to Die і
Crimson Desert.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/screenshots/main-window.png">
  <img src="../../../assets/screenshots/main-window-light.png" alt="Головне вікно Eidos на екземплярі Skyrim Special Edition. Ліворуч: список модів у порядку пріоритету, згрупований під кольоровими роздільниками Essentials, User Interface і Gameplay, з рядком Overwrite внизу. Праворуч: вкладка Plugins з порядком завантаження, індексом мода кожного плагіна і кнопкою Sort with LOOT." width="100%">
</picture>

> [!NOTE]
> Автор щодня грає в Skyrim SE через Eidos, зі SKSE, preloader'ами script
> extender, Creation Club, порядками завантаження, відсортованими LOOT, і
> збереженнями на кожен профіль. Поки що це єдине сімейство ігор, перевірене
> реальною грою. Ще десять ігор Bethesda та чотири інші під'єднані й чекають на
> тестувальників (див. [Підтримувані ігри](#підтримувані-ігри)). Результати з
> цих ігор пишіть у [трекер задач](https://github.com/Project-Colony/Eidos/issues).

## Чому Eidos

- Об'єднаний вигляд живе в приватному mount namespace, який бачить лише дерево
  процесів гри. Інші програми, друга гра теж, бачать справжню теку гри. Коли
  гра завершується чи її вбито, або коли машина втрачає живлення, namespace
  зникає разом зі своїми процесами.
- Кожен профіль має власні `modlist.txt`, `plugins.txt`, `loadorder.txt`, INI та
  збереження поверх однієї теки `mods/`, спільної для всіх профілів. При запуску
  файли плагінів і тека збережень профілю bind-монтуються поверх власних шляхів
  гри, тож зміна профілю змінює порядок завантаження і збереження разом.
- Eidos не встановлює ні setuid-помічника, ні системного демона, і не потребує
  ні `sudo setcap`, ні редагування `/etc/fuse.conf`. Демон FUSE працює від
  вашого імені на один запуск і завершується разом з грою.
- Перед кожним запуском Eidos зберігає знімок порядку завантаження. Якщо збій
  пошкоджує `plugins.txt`, вкладка Diagnostics порівнює його зі знімком, а
  *Restore the pre-session order* повертає старий порядок. Якщо гра лишає
  `plugins.txt`, де всі плагіни вимкнено, Eidos зберігає порядок завантаження
  профілю і показує причину.
- *Test run* запускає гру з модами профілю, без модів або лише з вибраними
  модами, які ввімкнено, плюс їхніми майстрами. Збереження, зміни INI, стан
  плагінів, вивід Overwrite і журнали цього запуску потрапляють у
  `<instance>/test-run/`, і коли гра завершується, ви залишаєте або викидаєте
  кожну групу. Записи поза ними, як-от у реєстр Wine, не перенаправляються
  ([Тестові запуски](docs/guide/usage.md#тестові-запуски)).
- Eidos індексує шари лише для читання один раз при монтуванні, тож пошук
  файлу - це одне звернення до хеша замість перевірки кожної теки мода. На реальному
  екземплярі Skyrim SE у звичайній грі це скоротило завантаження збереження
  приблизно з 20 секунд до 6-7, а кількість читань тек за одну сесію з 5,6
  мільйона до 335 тисяч
  ([internals/performance.md](../../../docs/internals/performance.md), англійською).

### Як він порівнюється

| | Eidos | MO2 через Wine | Fluorine-Manager | Limo / link-деплоєри |
|---|---|---|---|---|
| Менеджер працює нативно | так | ні, Windows-застосунок у Wine | так (порт на Qt) | так |
| Тека гри не зачеплена | так, завжди | так | так | ні, у неї пишуться посилання |
| Об'єднаний вигляд видимий для | лише гри | лише гри | усієї системи | н/д |
| Потрібне очищення після збою | ні | ні | відновлення після застряглого монтування | ручне un-deploy |
| Root-моди (ENB, preloader'и) | так, нативно | потрібен плагін | потрібен плагін | частково |
| Потрібні привілеї | немає | немає | редагування `/etc/fuse.conf` | немає |

У [project/landscape.md](../../../docs/project/landscape.md) (англійською) є
довша таблиця з усіма підходами під Linux.

## Працює як Mod Organizer 2

Головне вікно має двопанельну розкладку MO2. Список модів ліворуч іде в порядку
пріоритету: мод нижче в списку виграє конфлікти файлів у модів над ним. Рядок
Overwrite внизу виграє в усіх. У ньому лежать файли, які гра та ваші інструменти
пишуть через об'єднаний вигляд. Права панель має вкладку Plugins з порядком
завантаження і вкладки Data, Conflicts, Overwrite, Archives, Saves, Downloads та
Diagnostics. Профілі, роздільники, категорії й майстер першого запуску працюють
як в MO2.

Eidos читає і пише власні файли MO2, тож налаштування MO2 переходить без змін:

- Список Wabbajack, встановлений через CLF3 чи Jackify, або інший екземпляр MO2
  відкривається як портативний екземпляр Eidos. Eidos читає його теку `mods/`,
  кожен `profiles/<name>/modlist.txt` і списки плагінів та зберігає його
  `ModOrganizer.ini`.
- Eidos редагує `meta.ini` мода на місці й зберігає байт у байт кожен ключ,
  якого не змінює, тож версія, id на Nexus, категорія і схвалення з MO2
  повертаються без змін.
- Прихований файл отримує суфікс MO2 `.mohidden`, каталог категорій - це
  `categories.dat` і `nexuscatmap.dat` з MO2, а поруч із кожним завантаженням з
  Nexus лежить файл `.meta` у форматі MO2.
- *Import from MO2* у меню профілів переносить порядок модів і порядок
  завантаження профілю MO2 (`eidos import <game> <mo2-profile>` у терміналі).
  *Import from ModOrganizer.ini* у діалозі Executables додає інструменти списку
  Wabbajack чи екземпляра MO2 (`eidos tool <game> import-mo2 --write`).
  `eidos export` пише формат CSV з MO2.

## Запуск крок за кроком

```mermaid
flowchart TB
    accTitle: Як відбувається запуск через Eidos
    accDescr: Магазин запускає eidos-gui, який запускає eidos play. eidos play створює приватний mount namespace, де за шляхом Data гри лежить об'єднання FUSE з Overwrite, модів і власної теки Data гри. Гра читає об'єднаний вигляд, а її записи потрапляють в Overwrite. Інші програми бачать лише справжню теку гри, у яку ніколи нічого не пишеться.

    STORE["Steam, Heroic чи Legendary<br/>eidos-gui %command% або обгортка"]
    GUI["eidos-gui<br/>вікно, нічого не монтує"]
    CLI["eidos play<br/>монтує, запускає гру, розмонтовує"]

    subgraph NS["Приватний mount namespace, один на запуск"]
        subgraph STACK["Об'єднання Data, найвищий шар першим"]
            OW["Overwrite<br/>шар для запису"]
            MODS["Увімкнені моди<br/>за пріоритетом, верхній виграє"]
            BASE["Data гри<br/>найнижчий шар"]
        end
        VIEW["Об'єднаний вигляд<br/>FUSE, за власним шляхом Data гри"]
        GAME["Proton і гра"]
    end

    DISK[("Тека гри на диску<br/>ніколи не пишеться")]
    OTHER["Інші програми<br/>файловий менеджер, резервні копії, друга гра"]

    STORE --> GUI
    GUI -->|Run| CLI
    CLI -->|створює| NS
    OW ~~~ MODS ~~~ BASE
    STACK --> VIEW
    VIEW -->|віддається| GAME
    GAME -.->|нові та змінені файли| OW
    DISK -.->|монтування bind| BASE
    OTHER -->|бачать лише| DISK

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

Бордові блоки - частини Eidos. Overwrite з мідною рамкою - єдиний шар для
запису.

1. Магазин запускає `eidos-gui` з командою гри: Steam через параметр запуску
   гри, Heroic чи Legendary через Eidos, заданий обгорткою гри. Поки що нічого
   не змонтовано.
2. *Run* запускає `eidos play`, який створює приватний mount namespace.
3. Усередині нього `eidos play` bind-монтує справжню теку Data гри в екземпляр
   як найнижчий шар і монтує об'єднаний вигляд за власним шляхом Data гри:
   увімкнені моди над текою Data в порядку пріоритету й Overwrite згори як
   єдиний шар для запису.
4. Збереження та файли плагінів профілю bind-монтуються поверх шляхів гри. Друге
   об'єднання покриває корінь гри, коли цього потребують root-моди.
5. Proton і гра стартують усередині namespace, з команди, яку передав магазин.
   Eidos ніколи не запускає гру через Proton сам. Коли гра завершується,
   namespace зникає разом зі своїми монтуваннями.

[internals/architecture.md](../../../docs/internals/architecture.md)
(англійською) пояснює будову і чому використано FUSE.

## Що він робить

<table>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/conflicts-pane.png" width="100%" alt="Вкладка Conflicts: сім конфліктних модів і скільки спірних файлів виграє кожен, далі вісім спірних файлів текстур вибраного мода Skyrim 202X, кожен з позначкою, чи виграє його цей мод, чи програє Cathedral Landscapes або Majestic Mountains, і один конфлікт файлу всередині архіву з переможцем"><br><sub>Conflicts: кожен спірний файл і мод, який його виграє</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/executables-dialog.png" width="100%" alt="Діалог Executables з вибраним DynDOLOD: його шлях, передумови з трьома DLL, що постачаються з Eidos, і ненайденим .NET 10, Capture output into, залишений на Overwrite, і кнопки Pin to top, Hide from picker та Desktop shortcut"><br><sub>Executables: передумови інструмента і куди йде його вивід</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/data-pane.png" width="100%" alt="Вкладка Data: об'єднана тека Data у вигляді дерева, з модом чи Overwrite, звідки береться кожна тека й кожен файл, і кнопками Reveal, View та Hide в кожному рядку"><br><sub>Data: об'єднаний вигляд у вигляді дерева і мод, з якого взято кожен файл</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/diagnostics-pane.png" width="100%" alt="Вкладка Diagnostics без жодної знайденої проблеми: картки для файлів гри з кнопкою Freeze this version, розміру вікна, FUSE passthrough, дев'яти плагінів, чиї ліміти записів не вдалося перевірити, майстрів, згенерованих файлів, що лишилися в Overwrite, версії Proton з кнопкою Rebuild prefix, архіву, який не завантажує жоден плагін, і восьми плагінів script extender, що завантажилися"><br><sub>Diagnostics: що перевіряється до і після запуску</sub></td>
  </tr>
  <tr>
    <td colspan="2" valign="top"><img src="../../../assets/screenshots/fomod-installer-top.jpg" width="100%" alt="Інсталятор FOMOD на кроці 1 з 2: вибір текстур 1K, 2K чи 4K, два необов'язкові доповнення, зображення вибраного варіанта та його опис"><br><sub>Інсталятор FOMOD із зображенням і описом варіанта</sub></td>
  </tr>
</table>

### Моди та плагіни

- Eidos встановлює прості архіви, майстри FOMOD, пакунки Wrye Bash BAIN,
  контейнери OMOD з підтримуваними скриптами OBMM і все інше через ручний вибір.
  Перевстановлення чи оновлення мода FOMOD відкриває майстер з відповідями його
  останнього встановлення.
- Root-моди (preloader'и script extender, ENB, Engine Fixes) працюють без
  плагіна Root Builder.
- Порядок завантаження має вбудоване сортування LOOT, індекси модів такі, як їх
  обчислює гра, попередження про відсутні майстри, а ваші DLC та вміст Creation
  Club показані як некеровані рядки. Плагіни, які LOOT позначає як брудні,
  чистяться через QuickAutoClean від xEdit у мод `Cleaned plugins`, ніколи на
  місці.
- Ctrl+Z і Ctrl+Shift+Z скасовують і повторюють зміни списку модів та порядку
  завантаження. Для збережень Skyrim і Fallout 4 вимкнення чи видалення мода,
  який використовує одне з трьох найновіших збережень профілю, спершу питає й
  називає плагіни.

Стовпці, фільтри й жести мишею в списку модів описано в
[usage.md](docs/guide/usage.md#список-модів), а кожну вкладку вікна - в розділі
[Вкладки](docs/guide/usage.md#вкладки).

### Екземпляри та профілі

- Екземпляр буває глобальним, що лежить у
  `~/.local/share/Colony/Eidos/instances/`, або портативним: самодостатня тека,
  яку можна покласти будь-де й перенести, як портативні екземпляри MO2. Вікно,
  запуск зі Steam і кожна команда CLI використовують той, яким ви користувалися
  востаннє, а кожна команда приймає теку екземпляра замість ідентифікатора гри
  ([usage.md](docs/guide/usage.md#екземпляри-глобальні-та-портативні)).
- Збереження належать профілю. Для збережень Skyrim і Fallout 4 Eidos порівнює
  кожне збереження з вашими поточними плагінами і показує кнопку, що вмикає те,
  чого воно потребує. Після кожної сесії найновіші збереження копіюються назад у
  префікс для Steam Cloud.
- Екземпляр може запускати гру з копії її теки: власної копії списку Wabbajack
  або тієї, яку робить *Freeze this version*, тож оновлення магазину не змінює
  файли, з яких працює гра
  ([usage.md](docs/guide/usage.md#файли-гри-встановлення-з-магазину-або-копія)).
- Профіль може нести змінні запуску й обгортки для запусків своєї гри та
  інструментів, а *Backups* зберігає точки відновлення його списку модів,
  порядку завантаження та INI. `eidos sessions` перелічує записані запуски й
  порівнює один із поточним станом.
- Eidos 1.18.4 і старіші версії тримали свої файли в `~/.config/eidos/`,
  `~/.local/share/eidos/` і `~/.local/state/`. Перший запуск новішої версії
  переносить їх у теки Colony, перелічені в розділі
  [Конфіденційність](#конфіденційність)
  ([internals/paths.md](../../../docs/internals/paths.md#moving-off-the-old-layout), англійською).

### Nexus

- Вхід у Nexus через ваш браузер дає Eidos змогу приймати посилання Mod Manager
  Download з сайту, перевіряти оновлення й показувати авторів.
  `eidos nxm --register`, який `install.sh` запускає за вас, робить Eidos
  обробником `nxm://`.
- Оновлення йде за ланцюгом наступників, який автор задав на Nexus, і замінює
  теку мода новим файлом, а резервна копія старої пропонується. Мод зберігає
  пріоритет і стан ввімкнення, а відповіді FOMOD, збережені при встановленні,
  відтворюються.
- Колекції встановлюються за своїми рецептами з можливістю відновити перерваний
  процес і звітом про кроки, яких Eidos не підтримує. На безкоштовному
  обліковому записі Eidos по черзі відкриває сторінку Nexus кожного відсутнього
  обов'язкового файлу, а ви натискаєте кнопку завантаження на сторінці
  ([usage.md](docs/guide/usage.md#встановлення-колекції-nexus)).
- *Режим Offline* (Preferences, Nexus) припиняє доступ до Nexus і щоденну
  перевірку випусків.

### Інструменти

- xEdit, BodySlide, DynDOLOD та інші інструменти модингу працюють через
  об'єднаний вигляд усередині Wine-префікса гри (Proton-префікса Steam або того,
  який створив Heroic). Те, що вони пишуть, потрапляє в Overwrite, а
  *Create mod...* переносить це в новий мод.
- Для Skyrim SE Eidos знаходить SSEEdit, SSEEdit QuickAutoClean, PGPatcher,
  Pandora, Nemesis, FNIS, BodySlide, DynDOLOD, TexGen, xLODGen, Synthesis і
  BethINI Pie у теці гри, всередині мода або в теці інструментів, яку ви
  тримаєте поруч з іграми, кожен із потрібними йому середовищами виконання. Інші
  ігри мають власний список.
- Нічого не завантажується, доки ви не встановите передумови інструмента. Пакет
  випуску постачає інсталятори Visual C++ 2015-2022 і .NET 8 Desktop Runtime від
  Microsoft та середовище виконання .NET 10. Без пакета Eidos завантажує ті самі
  файли від Microsoft і перевіряє кожен за SHA-256, вбудованим в Eidos.

[guide/tools.md](docs/guide/tools.md) описує налаштування, середовища виконання
і вивід кожного інструмента.

### Діагностика

Вкладка Diagnostics перелічує відсутні майстри, архіви, яких не завантажує жоден
плагін, розходження списку модів і пошкоджений порядок завантаження, а після
запуску - плагіни, які лог script extender називає завантаженими. Інші картки
перевіряють відповідність script extender версії гри, параметр запуску Steam,
версію Proton, `PROTON_ENABLE_NVAPI` для DLSS, `enblocal.ini`,
`vm.max_map_count` і лог збою останньої сесії; усі картки перелічено в
[troubleshooting.md](docs/guide/troubleshooting.md#health-картки).

*Find the mod behind a problem* повторює тестові запуски з половиною
підозрюваних щоразу, тож 200 підозрюваних потребують близько 8 запусків
([usage.md](docs/guide/usage.md#як-знайти-мод-що-спричиняє-проблему)).
`eidos check <instance> [--json]` виконує перевірки, яким не потрібне вікно, і
завершується з кодом 1, коли знаходить проблему. *Copy report* копіює звіт із
вашою домашньою текою як `~` і вашим іменем користувача як `<user>`, а
*Save tree* на вкладці Data записує об'єднане дерево Data з джерелом кожного
файла, приховане так само.

## Підтримувані ігри

| Гра | Стан | Примітки |
|---|---|---|
| Skyrim Special Edition і Anniversary Edition | у неї грають щодня | SKSE, preloader'и, Creation Club, LOOT |
| Fallout 4 | під'єднаний від початку до кінця, потрібні тестувальники | F4SE підставляється автоматично, інвалідація архівів, порядок завантаження із зірочкою, LOOT, збереження `.fos` ([guide/fallout4.md](docs/guide/fallout4.md)) |
| Skyrim LE, Skyrim VR, Enderal SE, Fallout 4 VR, Starfield | під'єднані, потрібні тестувальники | |
| Fallout 3, Fallout NV, Oblivion, Morrowind | під'єднані, потрібні тестувальники | гра впорядковує плагіни за датами файлів; Eidos задає дати лише всередині монтування, один порядок на профіль |
| Stellar Blade | під'єднана, потрібні тестувальники | моди Unreal `.pak` у `~mods` |
| Stardew Valley | під'єднана, потрібні тестувальники | моди SMAPI, зі SMAPI, встановленим окремо; лише версія для Windows через Proton |
| 7 Days to Die | під'єднана, потрібні тестувальники | теки `Mods/` поруч із грою |
| Crimson Desert | під'єднана, потрібні тестувальники | лише кодові моди (ASI, ReShade, DLL-завантажувачі в `bin64`); моди даних PAZ не підтримуються |

Гра - це один файл TOML, а ваш власний можна покласти в
`~/.config/Colony/Eidos/games/` без перезбирання
([internals/adding-games.md](../../../docs/internals/adding-games.md), англійською).

## Встановлення

Вам потрібні:

- Linux x86_64. Бінарним файлам випусків потрібна glibc 2.39 або новіша.
- FUSE 3: `fusermount3` у вашому `PATH` і `/dev/fuse`, який може відкрити ваш
  користувач.
- Бінарний файл 7-Zip (`7z`, `7zz` чи `7za`) для архівів модів.
- Гра на Proton, яку магазин уже хоча б раз запускав, щоб її Wine-префікс
  існував. Eidos знаходить копію Steam кожної гри з розділу
  [Підтримувані ігри](#підтримувані-ігри). Він також знаходить копії GOG і Epic
  для Skyrim SE, копії Epic для Fallout 3 і Fallout: New Vegas та копію GOG для
  Stardew Valley, які запускаються через Heroic чи Legendary.
- Непривілейовані user namespace. Коли їх блокує налаштування ядра
  (`kernel.unprivileged_userns_clone=0`, `user.max_user_namespaces=0` або
  `kernel.apparmor_restrict_unprivileged_userns=1` з AppArmor), помилка запуску
  називає його і дає команду `sudo sysctl`, яка його змінює.

Далі:

1. Встановіть Eidos з Colony або завантажте `eidos-linux-bundle.tar.gz` з
   [останнього випуску](https://github.com/Project-Colony/Eidos/releases/latest),
   розпакуйте й виконайте `./install.sh` (див.
   [Пряме завантаження бінарних файлів](#пряме-завантаження-бінарних-файлів)).
2. У Steam клацніть правою кнопкою на грі, відкрийте Властивості й задайте в
   Параметрах запуску абсолютний шлях до Eidos, а за ним `%command%`, як у
   таблиці нижче.
3. Натисніть Грати. Eidos відкриється на екземплярі цієї гри. Встановіть моди,
   відсортуйте їх через LOOT і натисніть *Run*, щоб запустити гру через
   об'єднаний вигляд.

| Спосіб встановлення | Параметр запуску чи обгортка | Посібник |
|---|---|---|
| Colony | `~/.local/share/Colony/apps/Eidos/eidos-linux %command%` | [Через Colony](docs/guide/install.md#через-colony) |
| Пакет випуску | `~/.local/bin/eidos-gui %command%` або `/usr/local/bin/eidos-gui %command%` після `./install.sh --system` | [Пакет випуску](docs/guide/install.md#пакет-випуску) |
| Пакунок Arch | `/usr/bin/eidos-gui %command%` | [Arch](docs/guide/install.md#arch) |
| Збірка з джерельного коду через `just install` | `~/.local/bin/eidos-gui %command%` | [З джерельних кодів](docs/guide/install.md#з-джерельних-кодів) |
| Heroic, для копій GOG і Epic, названих вище | У налаштуваннях гри в Heroic обгортка з абсолютним шляхом до `eidos-gui` (чи `eidos-linux`) як виконуваним файлом і без аргументів | [Запуск гри](docs/guide/usage.md#запуск-гри) |
| Legendary без Heroic | `wrapper =` і абсолютний шлях до `eidos-gui` (чи `eidos-linux`) у розділі `[<app>]` гри в `~/.config/legendary/config.ini` або в розділі `[default]` | [Запуск гри](docs/guide/usage.md#запуск-гри) |

### Через Colony (рекомендовано)

Знайдіть Eidos у [Colony](https://github.com/Project-Colony/Colony) і встановіть
його. Оновлення приходять через лаунчер. Colony встановлює один файл,
`eidos-linux`: це вікно, а також командний рядок `eidos`, коли його викликають
через посилання з назвою `eidos`. Цей файл не містить ні допоміжної програми
перегляду моделей NIF, ні середовищ виконання Microsoft з пакета випуску. Без
допоміжної програми панель перегляду показує повідомлення, а все інше працює, і
Eidos завантажує середовище виконання від Microsoft, коли ви встановлюєте
передумови інструмента. [install.md](docs/guide/install.md#через-colony)
пояснює посилання `eidos` і обробник завантажень Nexus.

### Arch Linux

Eidos немає в AUR. З клону цього репозиторію PKGBUILD збирає поточний `main` як
пакунок `eidos-git`:

```bash
cd packaging && makepkg -si
```

Він встановлює `eidos`, `eidos-gui`, `eidos-nif-preview`, `eidos-fuse` і
`eidos-launch` у `/usr/bin`, з обробником `nxm://` для всієї системи, записом
робочого столу та іконками, і залежить від `fuse3`, `7zip` і `xdg-utils`. Теки
`runtimes/` у ньому немає, тож середовища виконання Microsoft завантажуються,
коли їх потребує інструмент. Щоб оновитися, знову виконайте `makepkg -si`.

### Пряме завантаження бінарних файлів

Візьміть файл з
[останнього випуску](https://github.com/Project-Colony/Eidos/releases/latest):

| Файл | Що це |
|---|---|
| `eidos-linux` | уся програма в одному файлі, так, як її встановлює Colony |
| `eidos-linux-bundle.tar.gz` | `eidos`, `eidos-gui`, допоміжна програма перегляду NIF, інсталятори Visual C++ 2015-2022 і .NET 8 Desktop Runtime та середовище виконання .NET 10, іконки, повідомлення про ліцензії та інсталятор, що реєструє запис робочого столу й обробник завантажень Nexus |

Спершу перевірте завантаження, як показано в розділі
[Політика підписування коду](#політика-підписування-коду), потім:

```bash
tar xzf eidos-linux-bundle.tar.gz
cd eidos-linux-bundle
./install.sh
```

Інсталятор кладе бінарні файли в `~/.local/bin` без sudo і копіює `runtimes/`
пакета до `~/.local/share/Colony/Eidos/runtimes`. Його параметри (`--system`,
`--bindir DIR`, `--from DIR` і `--cap` для експериментального FUSE passthrough)
описано в [install.md](docs/guide/install.md#пакет-випуску).

Eidos не оновлює себе сам. Щоб оновитися, виконайте `install.sh` з нового пакета
(інші способи описано в розділі [Оновлення](docs/guide/install.md#оновлення)).
Коли виходить новіший випуск, після Help у рядку меню з'являється посилання на
його нотатки про випуск; коли Eidos це перевіряє, сказано в рядку «Перевірка
випусків» у розділі [Конфіденційність](#конфіденційність).

### Збирання з джерельних кодів

```bash
git clone https://github.com/Project-Colony/Eidos && cd Eidos
just build
just install
```

Потрібні Rust 1.100 або новіший, а також `just`, CMake 3.20+ і компілятор C++17
для допоміжної програми перегляду NIF. `just build` використовує профіль release
з однією кодогенеративною одиницею і fat LTO, а `just profile=dev build`
компілює швидше. У [install.md](docs/guide/install.md#з-джерельних-кодів) є
час збирання, розміри бінарних файлів і команди без `just`.

### Параметри запуску Steam

Eidos виконується як команда запуску гри - саме так він монтує до старту гри.
Більшості конфігурацій потрібен лише цей рядок:

```
~/.local/bin/eidos-gui %command%
```

> [!IMPORTANT]
> Steam не читає ваш `PATH`. Вкажіть абсолютний шлях до вашої інсталяції, як
> його наведено в таблиці в розділі [Встановлення](#встановлення). Для Colony це
> `~/.local/share/Colony/apps/Eidos/eidos-linux`.

Якщо ви відкрили Eidos самі, а не натиснули Грати, *Run* передає гру її
магазину: виконує `steam -applaunch <appid>`, відкриває посилання
`heroic://launch` або виконує `legendary launch <app>`. Магазин потім застосовує
параметр запуску чи обгортку і знову запускає Eidos, а ви натискаєте *Run* у
цьому вікні. Коли налаштування магазину немає, *Run* нічого не запускає й
показує, яке налаштування додати. З *Start the game at once when a store opens
Eidos* (Preferences, типово вимкнено) Eidos виконує перевірки Diagnostics і
запускає гру, не показуючи свого вікна, коли нічого не потребує уваги.

Змінні середовища ставляться перед цим рядком. Їх можна поєднувати.

| Щоб отримати | Поставте перед рядком |
|---|---|
| DLSS із Community Shaders | `PROTON_ENABLE_NVAPI=1`. Без цього DLSS не запускається, і жодної помилки не з'являється; повний перелік - у [guide/graphics.md](docs/guide/graphics.md) |
| лічильник FPS на екрані | `DXVK_HUD=fps` |
| інтерполяцію кадрів на рівні драйвера без модів (RTX 40/50) | `NVPRESENT_ENABLE_SMOOTH_MOTION=1`, ніколи разом із власною генерацією кадрів Community Shaders |
| докладні логи для звіту про ваду | `EIDOS_LOG=debug` (логи сесій потрапляють у `~/.local/share/Colony/Eidos/logs/`) |
| закріпити цей запуск за одним портативним екземпляром | `EIDOS_INSTANCE=/path/to/folder`. Без цього Eidos відкриває екземпляр, яким ви користувалися востаннє |
| вікно для одного запуску, поки ввімкнено *Start the game at once* | `EIDOS_WINDOW=1` |

Для Community Shaders із DLSS і генерацією кадрів рядок стає таким:

```
PROTON_ENABLE_NVAPI=1 ~/.local/bin/eidos-gui %command%
```

Ті самі змінні можна задати в змінних запуску профілю: тоді вони зберігаються
для кожного профілю окремо й застосовуються також до запусків інструментів
([usage.md](docs/guide/usage.md#змінні-та-обгортки-для-профілю)). Налагоджувальні
перемикачі монтування (`EIDOS_FUSE_STATS`, `EIDOS_FUSE_THREADS`,
`EIDOS_FUSE_TRACE` і перемикачі бісекції кешу та індексу) описано в
[troubleshooting.md](docs/guide/troubleshooting.md#діагностика-vfs), а
`EIDOS_FUSE_PASSTHROUGH` - у розділі
[Чому passthrough вимкнений типово](docs/guide/troubleshooting.md#чому-passthrough-вимкнений-типово).

## Документація

Усе лежить у [docs/](../../../docs/), упорядковане за тим, хто читає, у
[docs/README.md](docs/README.md). Сторінки, потрібні більшості:

| Документ | Що в ньому |
|---|---|
| [guide/install.md](docs/guide/install.md) | як поставити Eidos на машину й скерувати на нього Steam |
| [guide/usage.md](docs/guide/usage.md) | CLI і GUI від початку до кінця |
| [guide/tools.md](docs/guide/tools.md) | xEdit, BodySlide, DynDOLOD: як їх додати і які середовища виконання вибирає їхня назва |
| [guide/fallout4.md](docs/guide/fallout4.md) | Fallout 4: чому йому не потрібен обхідний трюк при запуску, гілки версій, збій через уламки зброї на NVIDIA |
| [guide/graphics.md](docs/guide/graphics.md) | Community Shaders, DLSS і генерація кадрів: параметр запуску і налаштування, що мовчки їх вимикають |
| [guide/troubleshooting.md](docs/guide/troubleshooting.md) | коли щось не так: перемикачі, лічильники, відомі проблеми |

У [SECURITY.md](../../../SECURITY.md) (англійською) описано політику безпеки і
як повідомити про вразливість.

## Переклади

Сторінки, потрібні гравцеві, перекладено 15 мовами. Англійська - еталон: якщо
переклад із нею розходиться, правий англійський файл.

[Français](../fr/README.md) | [Русский](../ru/README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | [Português (BR)](../pt-BR/README.md) | [简体中文](../zh-CN/README.md) | [Polski](../pl/README.md) | [Italiano](../it/README.md) | [Українська](../uk/README.md) | [日本語](../ja/README.md) | [繁體中文](../zh-TW/README.md) | [Čeština](../cs/README.md) | [한국어](../ko/README.md) | [Türkçe](../tr/README.md) | [Nederlands](../nl/README.md)

Усе інше англійською: `docs/internals/`, `docs/project/`, `CHANGELOG.md` і
`SECURITY.md`. Кожен переклад несе хеш англійського файлу, з якого його
зроблено, і CI падає, доки застарілий переклад не оновлять і не поставлять
новий хеш
([internals/contributing.md](../../../docs/internals/contributing.md#build-and-test), англійською).

## Політика підписування коду

Кожен файл випуску підписує організація Project Colony у CI, ніколи не на машині
розробника. Поруч із кожним файлом на сторінці випуску:

| Файл | Що це |
|---|---|
| `<asset>.sig` | підпис ed25519 над файлом, зроблений ключем випусків організації |
| `<asset>.meta` | три рядки, що прив'язують файл до його імені, його sha256 і версії випуску |
| `<asset>.meta.sig` | підпис ed25519 над `.meta` |

Закритий ключ - це секрет організації, яким користується лише спільний
[робочий процес sign-and-publish](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/.github/workflows/sign-and-publish.yml)
у завданні, яке нічого не збирає; завдання, що компілюють Eidos, ніколи його не
бачать. Colony перевіряє всі три файли, перш ніж встановити чи оновити Eidos, і
відмовляється від випуску, старішого за встановлений. Щоб перевірити завантаження
самостійно за допомогою OpenSSL 3 (ті самі команди працюють для кожного файлу):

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

Як випуски збираються, підписуються і публікуються:
[design/releases.md](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/design/releases.md#5-signing).

## Конфіденційність

Eidos не надсилає ні телеметрії, ні аналітики, ні звітів про збої. Він не
з'єднується з жодним сервером, окрім наведених у цій таблиці, і лише для
названої там дії. Режим Offline (Preferences, Nexus) припиняє будь-які
з'єднання з Nexus і щоденну перевірку випусків.

| Дані | Зберігаються чи надсилаються | Куди і навіщо |
|---|---|---|
| Налаштування, список екземплярів, визначення ігор і маніфести розширень | зберігаються | `~/.config/Colony/Eidos/` |
| Екземпляри, середовища виконання інструментів, логи сесій | зберігаються | `~/.local/share/Colony/Eidos/` або тека, яку ви обрали для портативного екземпляра |
| Мастер-списки LOOT | зберігаються | `~/.cache/Colony/Eidos/loot/` |
| Перевірка випусків | надсилається | При старті, щонайбільше раз на добу, один запит до `api.github.com/repos/Project-Colony/Eidos/releases/latest`. Eidos читає лише тег випуску й нічого не завантажує. Вона типово ввімкнена й вимикається в Preferences, а в режимі Offline та для копії, встановленої під `/usr` поза `/usr/local`, яку оновлює менеджер пакетів, пропускається. [Заява GitHub про конфіденційність](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Вхід у Nexus | надсилається | Вхід відкриває `users.nexusmods.com` у вашому браузері, який повертає результат слухачеві, що його Eidos відкриває на `127.0.0.1` лише для цього входу. Потім Eidos обмінює його на токени на `users.nexusmods.com/oauth/token` і отримує відкриті ключі, якими Nexus їх підписує. [Політика конфіденційності Nexus Mods](https://help.nexusmods.com/article/20-privacy-policy) |
| Облікові дані Nexus | зберігаються | Токени доступу та оновлення, у `~/.config/Colony/Eidos/nexus.ini` з правами 0600. Рядок `api_key=`, записаний туди старішим Eidos, зберігається, але ніколи не читається. Його можна видалити. |
| Запити до Nexus | надсилаються | `api.nexusmods.com`, коли ви користуєтеся функцією Nexus: назва вашого облікового запису і статус premium, відомості про моди та файли, перевірки оновлень, колекції та посилання на завантаження. Ваші схвалення й відстежувані моди читаються при кожній перевірці оновлень і записуються, коли ви натискаєте Endorse чи Track. Вимоги модів, описи й журнали змін, а також пошук колекцій ідуть на `api.nexusmods.com/v2/graphql`. Кожен запит несе ваш токен доступу і називає Eidos та його версію. |
| Завантаження з Nexus | надсилаються | Файли, які ви запитуєте, з хоста CDN Nexus, названого в посиланні на завантаження; зберігаються в теці завантажень екземпляра з `.meta` у форматі MO2 поруч із кожним. |
| Посилання `nxm://` | зберігаються | `eidos nxm --register`, який `install.sh` запускає за вас, пише `~/.local/share/applications/eidos-nxm.desktop` і робить його обробником `nxm://` через `xdg-mime`, тож кнопка Mod Manager Download на сайті передає своє посилання Eidos. Пакунок Arch встановлює той самий запис для всієї системи. |
| Мастер-списки LOOT | надсилаються | `raw.githubusercontent.com/loot/...`, під час першого сортування LOOT для гри і щоразу, коли ви просите оновлення. Нічого вашого не надсилається. [Заява GitHub про конфіденційність](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Середовища виконання інструментів | надсилаються | Лише коли ви встановлюєте передумови інструмента, і лише те, чого не було в пакеті випуску (окремий файл `eidos-linux` і збірка з джерельного коду не містять нічого): середовище виконання .NET 10 з `builds.dotnet.microsoft.com` та інсталятори Visual C++ і .NET 8 з `download.visualstudio.microsoft.com`, кожен з яких відхиляється, якщо не збігається з SHA-256, вбудованим в Eidos; .NET 10 SDK, завжди з `builds.dotnet.microsoft.com` і з тією самою перевіркою; і `winetricks` для решти передумов (.NET Framework 4.8, XACT, .NET 6 і 7), який завантажує те, що встановлює, з Microsoft та інших хостів, якими користується winetricks. [Заява Microsoft про конфіденційність](https://www.microsoft.com/en-us/privacy/privacystatement) |
| Логи сесій | зберігаються | `~/.local/share/Colony/Eidos/logs/`, права 0600: десять сесій на екземпляр, прибираються через 30 днів. Ваша домашня тека записується як `~`, а ім'я користувача як `<user>`, тож лог можна вставити в issue як є. Вони ніколи не залишають вашу машину, якщо ви самі їх не надішлете. |
| Записи запусків | зберігаються | `<instance>/logs/sessions/`: для кожного запуску гри чи інструмента профіль, увімкнені моди з їхніми версіями та ідентифікаторами файлів Nexus, порядок плагінів, контрольна сума кожного INI профілю, версії гри й Eidos, код виходу та збереження, створені запуском. Зберігається 50 найновіших, `eidos sessions` їх читає, а `eidos pack` їх не включає. Вони лишаються на вашій машині. |
| Звіти про оновлення | зберігаються | `<instance>/logs/updates/<mod>.json`: що останнє оновлення чи Replace змінило в теці цього мода. `eidos pack` їх не включає. |
| Ярлики | зберігаються | `install.sh` пише `eidos.desktop` і його іконки в `~/.local/share`; ярлик інструмента чи профілю, який ви створюєте, потрапляє в `~/.local/share/applications`. |
| Сповіщення робочого столу | ні те, ні інше | Типово вимкнені. Коли ввімкнені, вони йдуть до служби сповіщень вашого робочого столу через D-Bus (`org.freedesktop.Notifications`) і називають завдання, що завершилося. |
| Посилання, які ви відкриваєте | ні те, ні інше | Сторінки модів та інші посилання відкриваються у вашому власному браузері через `xdg-open`. |
| Розширення | ні те, ні інше | Встановлені вами [розширення](docs/guide/extensions.md) працюють як окремі програми на вашій машині. Ця таблиця не описує, що вони роблять. |

## Ліцензія

Оригінальний код Eidos поширюється за GPL-3.0-or-later; див. [LICENSE](../../../LICENSE).
Ці частини поширюються за GPL-3.0 без варіанта «or later»:

- переклади скриптів OMOD в `eidos-install`; див.
  [відомості про первинних авторів](../../../crates/eidos-install/src/install/omod/known_handlers/UPSTREAM.md);
- допоміжна програма `eidos-nif-preview`, побудована на вбудованій бібліотеці nifly;
  див. [ліцензії та відомості про авторів її компонентів](../../../crates/eidos-nif-preview/UPSTREAM.md);
- крейти `esplugin` і `libloadorder`, з якими лінкується код порядку
  завантаження і які оголошують `GPL-3.0`.

Інші крейти Rust у бінарних файлах зберігають власні ліцензії (MIT, Apache-2.0,
BSD і подібні). Пакет випуску містить їхні повідомлення в `licenses/crates/`
разом з індексом кожного крейта та його ліцензії.

Бінарні файли також вбудовують вісім розповсюджуваних DLL DirectX від самої
Microsoft (`d3dcompiler_47`, `d3dcompiler_43`, `d3dx9_43` і `d3dx11_43`, 32- і
64-бітні), збережених стиснутими gzip (7,9 МБ замість 17,9 МБ). Eidos розпаковує
їх у префікс гри, коли вони потрібні моду чи інструменту. Вони лишаються під
умовами Microsoft для розповсюджуваних компонентів; див. їхнє
[походження](../../../crates/eidos-gamefeatures/assets/PROVENANCE.md).

Пакет випуску також містить у `runtimes/` інсталятори Visual C++ 2015-2022 від
Microsoft, інсталятор .NET 8 Desktop Runtime і zip середовища виконання .NET 10 у
тому вигляді, як їх публікує Microsoft. Їхні умови лежать у
`licenses/microsoft-runtimes/` (`vc_redist.txt`, `dotnet.txt`).

### Подяки

- [ModOrganizer2](https://github.com/ModOrganizer2/modorganizer) та
  [usvfs](https://github.com/ModOrganizer2/usvfs): Eidos повторює їхню поведінку,
  а його сумісність із MO2 звіряли з їхнім джерельним кодом
- [LOOT](https://loot.github.io/): рушій сортування, через libloot
- [Fluorine-Manager](https://github.com/SulfurNitride/Fluorine-Manager),
  [Limo](https://github.com/limo-app/limo) та інші менеджери під Linux:
  [project/landscape.md](../../../docs/project/landscape.md) (англійською)
  порівнює Eidos з кожним із них
