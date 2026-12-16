<!-- eidos-i18n: source=README.md sha=38e5a9b2ca920843d915c64d86cd6b89d8719221 -->

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/brand/png/eidos-logo-1024.png">
  <img src="../../../assets/brand/png/eidos-logo-light-1024.png" alt="Логотип Eidos: буква E с разорванными перекладинами рядом с полым ромбом" width="280">
</picture>

# Eidos

Нативный менеджер модов под Linux, который работает как Mod
Organizer 2 и никогда ничего не пишет в вашу папку игры.

[![Latest release](https://img.shields.io/github/v/release/Project-Colony/Eidos?label=release&color=801f2c)](https://github.com/Project-Colony/Eidos/releases/latest)
[![CI](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-801f2c)](../../../LICENSE)
[![Platform: Linux](https://img.shields.io/badge/platform-linux-801f2c)](#установка)
[![Colony app: system](https://img.shields.io/badge/Colony-system-801f2c)](https://github.com/Project-Colony/Colony)

[Установка](#установка) | [Параметры запуска Steam](#параметры-запуска-steam) | [Поддерживаемые игры](#поддерживаемые-игры) | [Документация](docs/README.md) | [Переводы](#переводы) | [Конфиденциальность](#конфиденциальность) | [Релизы](https://github.com/Project-Colony/Eidos/releases)

</div>

Под Linux Mod Organizer 2 работает через Wine. Limo пишет ссылки в папку игры, а
Fluorine-Manager монтирует вид ваших модов, который видит любая программа в
системе. Eidos - нативная программа, которая при каждом запуске собирает
объединённый вид ваших модов: монтирование FUSE внутри пространства имён
монтирования, которое видят только процессы игры. В папку игры ничего не
копируется, так что после сбоя нечего убирать. В Eidos есть описания игр для
Skyrim, Fallout, Oblivion, Morrowind, Starfield и Enderal, а также для Stellar
Blade, Stardew Valley, 7 Days to Die и Crimson Desert.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/screenshots/main-window.png">
  <img src="../../../assets/screenshots/main-window-light.png" alt="Главное окно Eidos на инстанции Skyrim Special Edition. Слева: список модов в порядке приоритета, сгруппированный под цветными разделителями Essentials, User Interface и Gameplay, со строкой Overwrite внизу. Справа: вкладка Plugins с порядком загрузки, индексом мода у каждого плагина и кнопкой Sort with LOOT." width="100%">
</picture>

> [!NOTE]
> Автор каждый день играет в Skyrim SE через Eidos, с SKSE, предзагрузчиками
> script extender, Creation Club, порядками загрузки, отсортированными LOOT, и
> сохранениями по профилям. Пока это единственное семейство игр, проверенное в
> реальной игре. Ещё десять игр Bethesda и четыре других подключены и ждут
> тестировщиков (см. [Поддерживаемые игры](#поддерживаемые-игры)). Результаты по
> этим играм пишите в [трекер задач](https://github.com/Project-Colony/Eidos/issues).

## Почему Eidos

- Объединённый вид живёт в приватном пространстве имён монтирования, которое
  видит только дерево процессов игры. Остальные программы, включая вторую игру,
  видят настоящую папку игры. Когда игра завершается, её убивают или у машины
  пропадает питание, пространство имён уходит вместе со своими процессами.
- У каждого профиля свои `modlist.txt`, `plugins.txt`, `loadorder.txt`, INI и
  сохранения поверх одной папки `mods/`, общей для всех профилей. При запуске
  файлы плагинов и папка сохранений профиля монтируются через bind поверх
  собственных путей игры, так что смена профиля меняет порядок загрузки и
  сохранения вместе.
- Eidos не ставит ни setuid-помощника, ни системного демона, и ему не нужны ни
  `sudo setcap`, ни правка `/etc/fuse.conf`. Демон FUSE работает от вашего
  пользователя на время одного запуска и завершается вместе с игрой.
- Перед каждым запуском Eidos сохраняет снимок порядка загрузки. Если сбой
  испортил `plugins.txt`, вкладка Diagnostics сравнивает его со снимком, а
  *Restore the pre-session order* возвращает прежний порядок. Если игра оставила
  `plugins.txt`, где выключены все плагины, Eidos сохраняет порядок загрузки
  профиля и показывает причину.
- *Test run* запускает игру с модами профиля, без модов или только с выбранными
  модами, которые включены, плюс их мастерами. Сохранения, изменения INI,
  состояние плагинов, вывод в Overwrite и журналы этого запуска попадают в
  `<instance>/test-run/`, и когда игра завершается, вы оставляете или
  выбрасываете каждую группу. Записи за их пределами, например в реестр Wine, не
  перенаправляются ([Тестовые запуски](docs/guide/usage.md#тестовые-запуски)).
- Eidos индексирует слои только для чтения один раз при монтировании, так что
  поиск файла - это один поиск по хешу, а не проверка каждой папки мода. На
  реальной инстанции Skyrim SE в обычной игре это сократило загрузку сохранения
  примерно с 20 секунд до 6-7, а число чтений каталогов за сессию с 5,6 миллиона
  до 335 тысяч
  ([internals/performance.md](../../../docs/internals/performance.md), на английском).

### Сравнение

| | Eidos | MO2 через Wine | Fluorine-Manager | Limo / развёртывание ссылками |
|---|---|---|---|---|
| Менеджер работает нативно | да | нет, приложение Windows в Wine | да (порт на Qt) | да |
| Папка игры не тронута | да, всегда | да | да | нет, в неё пишутся ссылки |
| Объединённый вид видно | только игре | только игре | всей системе | н/д |
| Нужна уборка после падения | нет | нет | восстановление зависшего монтирования | ручная отмена развёртывания |
| Root-моды (ENB, предзагрузчики) | да, нативно | нужен плагин | нужен плагин | частично |
| Нужны привилегии | нет | нет | правка `/etc/fuse.conf` | нет |

В [project/landscape.md](../../../docs/project/landscape.md) (на английском) есть
таблица подлиннее со всеми подходами под Linux.

## Работает как Mod Organizer 2

Главное окно устроено как в MO2, из двух панелей. Список модов слева идёт в
порядке приоритета: мод ниже в списке выигрывает конфликты файлов у модов над
ним. Строка Overwrite внизу выигрывает у всех. В ней лежат файлы, которые игра и
ваши инструменты пишут через объединённый вид. В правой панели есть вкладка
Plugins с порядком загрузки и вкладки Data, Conflicts, Overwrite, Archives, Saves,
Downloads и Diagnostics. Профили, разделители, категории и мастер первого запуска
работают как в MO2.

Eidos читает и пишет собственные файлы MO2, так что настройка MO2 переносится
без изменений:

- Список Wabbajack, установленный через CLF3 или Jackify, или другая инстанция
  MO2 открывается как портативная инстанция Eidos. Eidos читает её папку `mods/`,
  каждый `profiles/<name>/modlist.txt` и списки плагинов и сохраняет её
  `ModOrganizer.ini`.
- Eidos правит `meta.ini` мода на месте и сохраняет байт в байт каждый ключ,
  который не меняет, так что версия, id на Nexus, категория и одобрение из MO2
  возвращаются без изменений.
- Скрытый файл получает суффикс MO2 `.mohidden`, каталог категорий - это
  `categories.dat` и `nexuscatmap.dat` из MO2, а рядом с каждой загрузкой с Nexus
  лежит файл `.meta` в формате MO2.
- *Import from MO2* в меню профилей забирает порядок модов и порядок загрузки
  профиля MO2 (`eidos import <game> <mo2-profile>` в терминале).
  *Import from ModOrganizer.ini* в диалоге Executables добавляет инструменты
  списка Wabbajack или инстанции MO2 (`eidos tool <game> import-mo2 --write`).
  `eidos export` пишет формат CSV из MO2.

## Запуск по шагам

```mermaid
flowchart TB
    accTitle: Как проходит запуск через Eidos
    accDescr: Магазин запускает eidos-gui, который запускает eidos play. eidos play создаёт приватное пространство имён монтирования, где по пути Data игры лежит объединение FUSE из Overwrite, модов и собственной папки Data игры. Игра читает объединённый вид, а её записи попадают в Overwrite. Остальные программы видят только настоящую папку игры, в которую никогда ничего не пишется.

    STORE["Steam, Heroic или Legendary<br/>eidos-gui %command% или обёртка"]
    GUI["eidos-gui<br/>окно, ничего не монтирует"]
    CLI["eidos play<br/>монтирует, запускает игру, размонтирует"]

    subgraph NS["Приватное пространство имён монтирования, одно на запуск"]
        subgraph STACK["Объединение Data, верхний слой первым"]
            OW["Overwrite<br/>слой для записи"]
            MODS["Включённые моды<br/>по приоритету, верхний выигрывает"]
            BASE["Data игры<br/>нижний слой"]
        end
        VIEW["Объединённый вид<br/>FUSE, по собственному пути Data игры"]
        GAME["Proton и игра"]
    end

    DISK[("Папка игры на диске<br/>никогда не пишется")]
    OTHER["Остальные программы<br/>файловый менеджер, резервные копии, вторая игра"]

    STORE --> GUI
    GUI -->|Run| CLI
    CLI -->|создаёт| NS
    OW ~~~ MODS ~~~ BASE
    STACK --> VIEW
    VIEW -->|отдаётся| GAME
    GAME -.->|новые и изменённые файлы| OW
    DISK -.->|монтирование bind| BASE
    OTHER -->|видят только| DISK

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

Бордовые блоки - части Eidos. Overwrite с медной рамкой - единственный слой для
записи.

1. Магазин запускает `eidos-gui` с командой игры: Steam через параметр запуска
   игры, Heroic или Legendary через Eidos, заданный обёрткой игры. Пока ничего не
   смонтировано.
2. *Run* запускает `eidos play`, который создаёт приватное пространство имён
   монтирования.
3. Внутри него `eidos play` монтирует через bind настоящую папку Data игры в
   инстанцию как нижний слой и монтирует объединённый вид по собственному пути
   Data игры: включённые моды над папкой Data в порядке приоритета и Overwrite
   сверху как единственный слой для записи.
4. Сохранения и файлы плагинов профиля монтируются через bind поверх путей игры.
   Второе объединение покрывает корень игры, когда это нужно root-модам.
5. Proton и игра стартуют внутри пространства имён, из команды, которую передал
   магазин. Сам Eidos никогда не запускает игру через Proton. Когда игра
   завершается, пространство имён уходит вместе со своими монтированиями.

[internals/architecture.md](../../../docs/internals/architecture.md) (на
английском) объясняет устройство и почему используется FUSE.

## Что он делает

<table>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/conflicts-pane.png" width="100%" alt="Вкладка Conflicts: семь конфликтующих модов и сколько спорных файлов выигрывает каждый, затем восемь спорных файлов текстур выбранного мода Skyrim 202X, каждый с пометкой, выигрывает ли его этот мод или проигрывает Cathedral Landscapes или Majestic Mountains, и один конфликт файла внутри архива с победителем"><br><sub>Conflicts: каждый спорный файл и мод, который его выигрывает</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/executables-dialog.png" width="100%" alt="Диалог Executables с выбранным DynDOLOD: его путь, prerequisites с тремя DLL, которые идут с Eidos, и ненайденным .NET 10, Capture output into, оставленный на Overwrite, и кнопки Pin to top, Hide from picker и Desktop shortcut"><br><sub>Executables: prerequisites инструмента и куда идёт его вывод</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/data-pane.png" width="100%" alt="Вкладка Data: объединённая папка Data в виде дерева, с модом или Overwrite, откуда берётся каждая папка и каждый файл, и кнопками Reveal, View и Hide в каждой строке"><br><sub>Data: объединённый вид в виде дерева и мод, из которого взят каждый файл</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/diagnostics-pane.png" width="100%" alt="Вкладка Diagnostics без найденных проблем: карточки для файлов игры с кнопкой Freeze this version, размера окна, FUSE passthrough, девяти плагинов, чьи лимиты записей не удалось проверить, мастеров, сгенерированных файлов, оставшихся в Overwrite, версии Proton с кнопкой Rebuild prefix, архива, который не загружает ни один плагин, и восьми загрузившихся плагинов script extender"><br><sub>Diagnostics: что проверяется до и после запуска</sub></td>
  </tr>
  <tr>
    <td colspan="2" valign="top"><img src="../../../assets/screenshots/fomod-installer-top.jpg" width="100%" alt="Установщик FOMOD на шаге 1 из 2: выбор текстур 1K, 2K или 4K, два необязательных дополнения, картинка выбранного варианта и его описание"><br><sub>Установщик FOMOD с картинкой и описанием варианта</sub></td>
  </tr>
</table>

### Моды и плагины

- Eidos устанавливает простые архивы, мастера FOMOD, пакеты Wrye Bash BAIN,
  контейнеры OMOD с поддерживаемыми скриптами OBMM и всё остальное через ручной
  выбор. Переустановка или обновление мода FOMOD открывает мастер с ответами его
  последней установки.
- Root-моды (предзагрузчики script extender, ENB, Engine Fixes) работают без
  плагина Root Builder.
- В порядок загрузки встроена сортировка LOOT, индексы модов в том виде, как их
  считает игра, предупреждения об отсутствующих мастерах, а ваш контент DLC и
  Creation Club показан как неуправляемые строки. Плагины, которые LOOT помечает
  как грязные, очищаются через QuickAutoClean из xEdit в мод `Cleaned plugins`,
  никогда не на месте.
- Ctrl+Z и Ctrl+Shift+Z отменяют и возвращают изменения списка модов и порядка
  загрузки. Для сохранений Skyrim и Fallout 4 отключение или удаление мода,
  который использует одно из трёх новейших сохранений профиля, сначала
  спрашивает и называет плагины.

Столбцы, фильтры и жесты мыши в списке модов описаны в
[usage.md](docs/guide/usage.md#список-модов), а каждая вкладка окна - в разделе
[Вкладки](docs/guide/usage.md#вкладки).

### Инстанции и профили

- Инстанция бывает глобальной, хранящейся в
  `~/.local/share/Colony/Eidos/instances/`, или портативной: самодостаточная
  папка, которую можно положить куда угодно и перенести, как портативные
  инстанции MO2. Окно, запуск из Steam и каждая команда CLI используют ту, с
  которой вы работали последней, а каждая команда принимает папку инстанции
  вместо идентификатора игры
  ([usage.md](docs/guide/usage.md#инстанции-глобальные-и-портативные)).
- Сохранения принадлежат профилю. Для сохранений Skyrim и Fallout 4 Eidos
  сравнивает каждое сохранение с вашими текущими плагинами и показывает кнопку,
  которая включает то, что ему нужно. После каждой сессии новейшие сохранения
  копируются обратно в префикс для Steam Cloud.
- Инстанция может запускать игру из копии её папки: собственной копии списка
  Wabbajack или той, что делает *Freeze this version*, так что обновление
  магазина не меняет файлы, которые запускает игра
  ([usage.md](docs/guide/usage.md#файлы-игры-установка-из-магазина-или-копия)).
- Профиль может нести переменные запуска и обёртки для запусков своей игры и
  инструментов, а *Backups* хранит точки восстановления его списка модов, порядка
  загрузки и INI. `eidos sessions` перечисляет записанные запуски и сравнивает
  один из них с текущим состоянием.
- Eidos 1.18.4 и более ранние версии хранили свои файлы в `~/.config/eidos/`,
  `~/.local/share/eidos/` и `~/.local/state/`. Первый запуск более новой версии
  переносит их в папки Colony, перечисленные в разделе
  [Конфиденциальность](#конфиденциальность)
  ([internals/paths.md](../../../docs/internals/paths.md#moving-off-the-old-layout), на английском).

### Nexus

- Вход в Nexus через ваш браузер позволяет Eidos принимать ссылки Mod Manager
  Download с сайта, проверять обновления и показывать авторов.
  `eidos nxm --register`, которую `install.sh` запускает за вас, делает Eidos
  обработчиком `nxm://`.
- Обновление следует по цепочке преемников, заданной автором на Nexus, и
  заменяет папку мода новым файлом, а резервная копия старой предлагается. Мод
  сохраняет приоритет и состояние включённости, а ответы FOMOD, сохранённые при
  установке, воспроизводятся.
- Коллекции устанавливаются по своим рецептам с возобновляемым ходом выполнения и
  отчётом о шагах, которые Eidos не поддерживает. На бесплатной учётной записи
  Eidos по очереди открывает страницу Nexus каждого недостающего обязательного
  файла, а вы нажимаете на странице кнопку загрузки
  ([usage.md](docs/guide/usage.md#установка-коллекции-nexus)).
- *Режим Offline* (Preferences, Nexus) останавливает доступ к Nexus и ежедневную
  проверку релиза.

### Инструменты

- xEdit, BodySlide, DynDOLOD и другие инструменты для модов запускаются через
  объединённый вид внутри Wine-префикса игры (Proton-префикса Steam или префикса,
  который настроил Heroic). То, что они пишут, попадает в Overwrite, а
  *Create mod...* переносит это в новый мод.
- Для Skyrim SE Eidos находит SSEEdit, SSEEdit QuickAutoClean, PGPatcher,
  Pandora, Nemesis, FNIS, BodySlide, DynDOLOD, TexGen, xLODGen, Synthesis и
  BethINI Pie в папке игры, внутри мода или в папке инструментов, которую вы
  держите рядом с играми, каждый со средами выполнения, которые ему нужны. У
  других игр свой список.
- Ничего не скачивается, пока вы не установите prerequisites инструмента. Набор
  релиза поставляет установщики Visual C++ 2015-2022 и .NET 8 Desktop Runtime от
  Microsoft и среду .NET 10. Без набора Eidos скачивает те же файлы с сайта
  Microsoft и проверяет каждый по SHA-256, встроенному в Eidos.

[guide/tools.md](docs/guide/tools.md) описывает настройку, среды выполнения и
вывод каждого инструмента.

### Диагностика

Вкладка Diagnostics перечисляет отсутствующие мастера, архивы, которые не
загружает ни один плагин, дрейф списка модов и повреждённый порядок загрузки, а
после запуска - плагины, которые журнал script extender называет загруженными.
Другие карточки проверяют script extender на соответствие версии игры, параметр
запуска Steam, версию Proton, `PROTON_ENABLE_NVAPI` для DLSS, `enblocal.ini`,
`vm.max_map_count` и журнал краха последней сессии; все карточки перечислены в
[troubleshooting.md](docs/guide/troubleshooting.md#карточки-health).

*Find the mod behind a problem* повторяет тестовые запуски, каждый раз с
половиной подозреваемых, так что 200 подозреваемых требуют примерно 8 запусков
([usage.md](docs/guide/usage.md#поиск-мода-вызывающего-проблему)).
`eidos check <instance> [--json]` выполняет проверки, которым не нужно окно, и
завершается с кодом 1, когда находит проблему. *Copy report* копирует отчёт, где
домашняя папка записана как `~`, а имя пользователя как `<user>`, а *Save tree*
во вкладке Data записывает объединённое дерево Data с источником каждого файла,
скрытым так же.

## Поддерживаемые игры

| Игра | Состояние | Примечания |
|---|---|---|
| Skyrim Special Edition и Anniversary Edition | играется каждый день | SKSE, предзагрузчики, Creation Club, LOOT |
| Fallout 4 | подключён от начала до конца, нужны тестировщики | F4SE подставляется автоматически, инвалидация архивов, порядок загрузки со звёздочками, LOOT, сохранения `.fos` ([guide/fallout4.md](docs/guide/fallout4.md)) |
| Skyrim LE, Skyrim VR, Enderal SE, Fallout 4 VR, Starfield | подключены, нужны тестировщики | |
| Fallout 3, Fallout NV, Oblivion, Morrowind | подключены, нужны тестировщики | игра упорядочивает плагины по датам файлов; Eidos задаёт даты только внутри монтирования, один порядок на профиль |
| Stellar Blade | подключена, нужны тестировщики | моды Unreal `.pak` в `~mods` |
| Stardew Valley | подключена, нужны тестировщики | моды SMAPI, SMAPI устанавливается отдельно; только версия для Windows через Proton |
| 7 Days to Die | подключена, нужны тестировщики | папки `Mods/` рядом с игрой |
| Crimson Desert | подключена, нужны тестировщики | только моды с кодом (ASI, ReShade, DLL-загрузчики в `bin64`); моды данных PAZ не поддерживаются |

Игра - это один файл TOML, и ваш можно положить в
`~/.config/Colony/Eidos/games/` без пересборки
([internals/adding-games.md](../../../docs/internals/adding-games.md), на английском).

## Установка

Вам нужны:

- Linux x86_64. Бинарным файлам релизов нужна glibc 2.39 или новее.
- FUSE 3: `fusermount3` в вашем `PATH` и `/dev/fuse`, который может открыть ваш
  пользователь.
- Бинарный файл 7-Zip (`7z`, `7zz` или `7za`) для архивов модов.
- Игра на Proton, которую магазин уже запускал хотя бы раз, чтобы её Wine-префикс
  существовал. Eidos находит копию Steam каждой игры из раздела
  [Поддерживаемые игры](#поддерживаемые-игры). Он также находит копии GOG и Epic
  для Skyrim SE, копии Epic для Fallout 3 и Fallout: New Vegas и копию GOG для
  Stardew Valley, которые запускаются через Heroic или Legendary.
- Непривилегированные пространства имён пользователей. Когда их блокирует
  настройка ядра (`kernel.unprivileged_userns_clone=0`,
  `user.max_user_namespaces=0` или `kernel.apparmor_restrict_unprivileged_userns=1`
  из AppArmor), ошибка запуска называет её и даёт команду `sudo sysctl`, которая
  её меняет.

Затем:

1. Установите Eidos из Colony или скачайте `eidos-linux-bundle.tar.gz` из
   [последнего релиза](https://github.com/Project-Colony/Eidos/releases/latest),
   распакуйте и выполните `./install.sh` (см.
   [Прямая загрузка бинарных файлов](#прямая-загрузка-бинарных-файлов)).
2. В Steam щёлкните правой кнопкой по игре, откройте Свойства и задайте в
   Параметрах запуска абсолютный путь к Eidos, а за ним `%command%`, как в
   таблице ниже.
3. Нажмите Играть. Eidos откроется на инстанции этой игры. Установите моды,
   отсортируйте их через LOOT и нажмите *Run*, чтобы запустить игру через
   объединённый вид.

| Способ установки | Параметр запуска или обёртка | Руководство |
|---|---|---|
| Colony | `~/.local/share/Colony/apps/Eidos/eidos-linux %command%` | [Через Colony](docs/guide/install.md#через-colony) |
| Набор релиза | `~/.local/bin/eidos-gui %command%` или `/usr/local/bin/eidos-gui %command%` после `./install.sh --system` | [Набор релиза](docs/guide/install.md#набор-релиза) |
| Пакет Arch | `/usr/bin/eidos-gui %command%` | [Arch](docs/guide/install.md#arch) |
| Сборка из исходников через `just install` | `~/.local/bin/eidos-gui %command%` | [Из исходников](docs/guide/install.md#из-исходников) |
| Heroic, для копий GOG и Epic, названных выше | В настройках игры в Heroic обёртка с абсолютным путём к `eidos-gui` (или `eidos-linux`) в качестве исполняемого файла и без аргументов | [Запуск игры](docs/guide/usage.md#запуск-игры) |
| Legendary без Heroic | `wrapper =` и абсолютный путь к `eidos-gui` (или `eidos-linux`) в разделе `[<app>]` игры в `~/.config/legendary/config.ini` или в разделе `[default]` | [Запуск игры](docs/guide/usage.md#запуск-игры) |

### Через Colony (рекомендуется)

Найдите Eidos в [Colony](https://github.com/Project-Colony/Colony) и установите
его. Обновления приходят через лаунчер. Colony устанавливает один файл,
`eidos-linux`: окно, а также командную строку `eidos`, когда он вызван через
ссылку с именем `eidos`. В этом файле нет ни вспомогательной программы
предпросмотра моделей NIF, ни сред выполнения Microsoft из набора релиза. Без
вспомогательной программы панель предпросмотра показывает уведомление, а всё
остальное работает, и среду выполнения Eidos скачивает с сайта Microsoft, когда
вы устанавливаете prerequisites инструмента.
[install.md](docs/guide/install.md#через-colony) объясняет ссылку `eidos` и
обработчик загрузок Nexus.

### Arch Linux

Eidos нет в AUR. Из клона этого репозитория PKGBUILD собирает текущий `main` как
пакет `eidos-git`:

```bash
cd packaging && makepkg -si
```

Он устанавливает `eidos`, `eidos-gui`, `eidos-nif-preview`, `eidos-fuse` и
`eidos-launch` в `/usr/bin`, с обработчиком `nxm://` для всей системы, ярлыком
рабочего стола и значками, и зависит от `fuse3`, `7zip` и `xdg-utils`. Папки
`runtimes/` в нём нет, так что среды выполнения Microsoft скачиваются, когда они
нужны инструменту. Чтобы обновиться, снова выполните `makepkg -si`.

### Прямая загрузка бинарных файлов

Возьмите файл из
[последнего релиза](https://github.com/Project-Colony/Eidos/releases/latest):

| Файл | Что это |
|---|---|
| `eidos-linux` | вся программа в одном файле, как её устанавливает Colony |
| `eidos-linux-bundle.tar.gz` | `eidos`, `eidos-gui`, вспомогательная программа предпросмотра NIF, установщики Visual C++ 2015-2022 и .NET 8 Desktop Runtime и среда .NET 10, значки, уведомления о лицензиях и установщик, регистрирующий запись рабочего стола и обработчик загрузок Nexus |

Сначала проверьте загрузку, как показано в разделе
[Политика подписи кода](#политика-подписи-кода), затем:

```bash
tar xzf eidos-linux-bundle.tar.gz
cd eidos-linux-bundle
./install.sh
```

Установщик кладёт бинарные файлы в `~/.local/bin` без sudo и копирует `runtimes/`
из набора в `~/.local/share/Colony/Eidos/runtimes`. Его параметры (`--system`,
`--bindir DIR`, `--from DIR` и `--cap` для экспериментального FUSE passthrough)
описаны в [install.md](docs/guide/install.md#набор-релиза).

Eidos сам не обновляется. Чтобы обновиться, выполните `install.sh` из нового
набора (другие способы описаны в разделе
[Обновление](docs/guide/install.md#обновление)). Когда выходит более новый
релиз, после Help в строке меню появляется ссылка на его заметки о выпуске;
когда Eidos это проверяет, сказано в строке «Проверка релиза» в разделе
[Конфиденциальность](#конфиденциальность).

### Сборка из исходников

```bash
git clone https://github.com/Project-Colony/Eidos && cd Eidos
just build
just install
```

Нужны Rust 1.100 или новее, а также `just`, CMake 3.20+ и компилятор C++17 для
вспомогательной программы предпросмотра NIF. `just build` использует профиль
release с одним codegen unit и fat LTO, а `just profile=dev build` компилирует
быстрее. В [install.md](docs/guide/install.md#из-исходников) есть время сборки,
размеры бинарных файлов и команды без `just`.

### Параметры запуска Steam

Eidos запускается как команда запуска игры, и именно так он успевает
смонтировать вид до её старта. Большинству настроек нужна только эта строка:

```
~/.local/bin/eidos-gui %command%
```

> [!IMPORTANT]
> Steam не читает ваш `PATH`. Укажите абсолютный путь вашей установки, как он
> приведён в таблице в разделе [Установка](#установка). Из Colony это
> `~/.local/share/Colony/apps/Eidos/eidos-linux`.

Если вы открыли Eidos сами, а не нажали Играть, *Run* передаёт игру её магазину:
выполняет `steam -applaunch <appid>`, открывает ссылку `heroic://launch` или
выполняет `legendary launch <app>`. Магазин затем применяет параметр запуска или
обёртку и снова запускает Eidos, и вы нажимаете *Run* в этом окне. Когда
настройки магазина нет, *Run* ничего не запускает и показывает, какую настройку
добавить. При включённом *Start the game at once when a store opens Eidos*
(Preferences, по умолчанию выключено) Eidos выполняет проверки Diagnostics и
запускает игру, не показывая окна, когда ничто не требует внимания.

Переменные окружения ставятся перед этой строкой. Их можно сочетать.

| Чтобы получить | Поставьте перед строкой |
|---|---|
| DLSS с Community Shaders | `PROTON_ENABLE_NVAPI=1`. Без него DLSS не запускается, и никакой ошибки не появляется; полный список проверок - в [guide/graphics.md](docs/guide/graphics.md) |
| счётчик FPS на экране | `DXVK_HUD=fps` |
| интерполяцию кадров на уровне драйвера без модов (RTX 40/50) | `NVPRESENT_ENABLE_SMOOTH_MOTION=1`, никогда вместе с собственной генерацией кадров Community Shaders |
| подробные журналы для отчёта об ошибке | `EIDOS_LOG=debug` (журналы сессий попадают в `~/.local/share/Colony/Eidos/logs/`) |
| этот запуск, привязанный к одной портативной инстанции | `EIDOS_INSTANCE=/path/to/folder`. Без него Eidos открывает инстанцию, с которой вы работали последней |
| окно для одного запуска при включённом *Start the game at once* | `EIDOS_WINDOW=1` |

Для Community Shaders с DLSS и генерацией кадров строка становится такой:

```
PROTON_ENABLE_NVAPI=1 ~/.local/bin/eidos-gui %command%
```

Те же переменные можно положить в переменные запуска профиля: тогда они хранятся
по профилям и применяются и к запускам инструментов
([usage.md](docs/guide/usage.md#переменные-и-обёртки-по-профилям)). Отладочные
переключатели монтирования (`EIDOS_FUSE_STATS`, `EIDOS_FUSE_THREADS`,
`EIDOS_FUSE_TRACE` и переключатели бисекции кэша и индекса) описаны в
[troubleshooting.md](docs/guide/troubleshooting.md#диагностика-vfs), а
`EIDOS_FUSE_PASSTHROUGH` - в разделе
[Почему passthrough выключен по умолчанию](docs/guide/troubleshooting.md#почему-passthrough-выключен-по-умолчанию).

## Документация

Всё лежит в [docs/](docs/), с указателем по тому, кто читает, в
[docs/README.md](docs/README.md). Страницы, которые нужны большинству:

| Документ | Что в нём |
|---|---|
| [guide/install.md](docs/guide/install.md) | как поставить Eidos на машину и указать на него Steam |
| [guide/usage.md](docs/guide/usage.md) | командная строка и GUI от начала до конца |
| [guide/tools.md](docs/guide/tools.md) | xEdit, BodySlide, DynDOLOD: как их добавить и какие среды выполнения выбирает их имя |
| [guide/fallout4.md](docs/guide/fallout4.md) | Fallout 4: почему ему не нужен обходной трюк при запуске, ветки версий, падение из-за обломков оружия на NVIDIA |
| [guide/graphics.md](docs/guide/graphics.md) | Community Shaders, DLSS и генерация кадров: параметр запуска и настройки, которые молча их отключают |
| [guide/troubleshooting.md](docs/guide/troubleshooting.md) | когда что-то не так: переключатели, счётчики, известные проблемы |

В [SECURITY.md](../../../SECURITY.md) (на английском) описаны политика
безопасности и то, как сообщить об уязвимости.

## Переводы

Страницы, нужные игроку, переведены на 15 языков. Каноничен английский: когда
перевод с ним расходится, прав английский файл.

[Français](../fr/README.md) | [Русский](README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | [Português (BR)](../pt-BR/README.md) | [简体中文](../zh-CN/README.md) | [Polski](../pl/README.md) | [Italiano](../it/README.md) | [Українська](../uk/README.md) | [日本語](../ja/README.md) | [繁體中文](../zh-TW/README.md) | [Čeština](../cs/README.md) | [한국어](../ko/README.md) | [Türkçe](../tr/README.md) | [Nederlands](../nl/README.md)

Всё остальное на английском: `docs/internals/`, `docs/project/`, `CHANGELOG.md`
и `SECURITY.md`. Каждый перевод несёт хеш английского файла, с которого он
сделан, и CI падает, пока устаревший перевод не обновят и не перештампуют
([internals/contributing.md](../../../docs/internals/contributing.md#build-and-test), на английском).

## Политика подписи кода

Каждый файл релиза подписывается организацией Project Colony в CI и никогда - на
машине разработчика. Рядом с каждым файлом на странице релиза:

| Файл | Что это |
|---|---|
| `<asset>.sig` | подпись ed25519 над файлом, сделанная ключом релизов организации |
| `<asset>.meta` | три строки, связывающие файл с его именем, его sha256 и версией релиза |
| `<asset>.meta.sig` | подпись ed25519 над `.meta` |

Закрытый ключ - секрет организации; им пользуется только общий
[рабочий процесс sign-and-publish](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/.github/workflows/sign-and-publish.yml)
в задании, которое ничего не собирает; задания, компилирующие Eidos, его никогда
не видят. Colony проверяет все три файла, прежде чем устанавливать или обновлять
Eidos, и отказывается от релиза старше установленного. Чтобы проверить загрузку
самостоятельно с помощью OpenSSL 3 (те же команды работают для любого файла):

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

Как релизы собираются, подписываются и публикуются (на английском):
[design/releases.md](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/design/releases.md#5-signing).

## Конфиденциальность

Eidos не отправляет телеметрию, аналитику и отчёты о сбоях. Он подключается только к
серверам из этой таблицы и только для названного там действия. Режим Offline
(Preferences, Nexus) прекращает любые подключения к Nexus и ежедневную проверку
релиза.

| Данные | Хранятся или отправляются | Где и зачем |
|---|---|---|
| Настройки, список инстанций, описания игр и манифесты расширений | хранятся | `~/.config/Colony/Eidos/` |
| Инстанции, среды выполнения инструментов, журналы сессий | хранятся | `~/.local/share/Colony/Eidos/` или папка, которую вы выбрали для портативной инстанции |
| Masterlist LOOT | хранятся | `~/.cache/Colony/Eidos/loot/` |
| Проверка релиза | отправляется | При запуске, не чаще раза в сутки, один запрос к `api.github.com/repos/Project-Colony/Eidos/releases/latest`. Eidos читает только тег релиза и ничего не скачивает. По умолчанию включена, отключается в Preferences, пропускается в режиме Offline и для копии, установленной в `/usr` вне `/usr/local`, которую обновляет менеджер пакетов. [Заявление GitHub о конфиденциальности](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Вход в Nexus | отправляется | Вход открывает `users.nexusmods.com` в вашем браузере, который передаёт результат обратно слушателю, открытому Eidos на `127.0.0.1` только на время этого входа. Затем Eidos обменивает его на токены по адресу `users.nexusmods.com/oauth/token` и получает открытые ключи, которыми Nexus их подписывает. [Политика конфиденциальности Nexus Mods](https://help.nexusmods.com/article/20-privacy-policy) |
| Учётные данные Nexus | хранятся | Токены доступа и обновления, в `~/.config/Colony/Eidos/nexus.ini` с правами 0600. Строка `api_key=`, записанная туда более старым Eidos, сохраняется, но никогда не читается. Её можно удалить. |
| Запросы к Nexus | отправляются | `api.nexusmods.com`, когда вы пользуетесь функцией Nexus: имя вашей учётной записи и статус premium, сведения о модах и файлах, проверки обновлений, коллекции и ссылки на загрузку. Ваши одобрения и отслеживаемые моды читаются при каждой проверке обновлений и записываются, когда вы нажимаете Endorse или Track. Требования модов, описания и списки изменений, а также поиск коллекций идут на `api.nexusmods.com/v2/graphql`. Каждый запрос несёт ваш токен доступа и называет Eidos и его версию. |
| Загрузки с Nexus | отправляются | Файлы, которые вы запросили, с узла CDN Nexus, указанного в ссылке на загрузку; сохраняются в папке загрузок инстанции с файлом `.meta` в формате MO2 рядом с каждым. |
| Ссылки `nxm://` | хранятся | `eidos nxm --register`, которую `install.sh` запускает за вас, записывает `~/.local/share/applications/eidos-nxm.desktop` и делает его обработчиком `nxm://` через `xdg-mime`, так что кнопка Mod Manager Download на сайте передаёт свою ссылку Eidos. Пакет Arch устанавливает тот же ярлык для всей системы. |
| Masterlist LOOT | отправляются | `raw.githubusercontent.com/loot/...`, при первой сортировке LOOT для игры и всякий раз, когда вы запрашиваете обновление. Ничего вашего не отправляется. [Заявление GitHub о конфиденциальности](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Среды выполнения инструментов | отправляются | Только когда вы устанавливаете prerequisites инструмента и только то, чего не поставил набор релиза (отдельный файл `eidos-linux` и сборка из исходников не поставляют ничего): среда .NET 10 с `builds.dotnet.microsoft.com` и установщики Visual C++ и .NET 8 с `download.visualstudio.microsoft.com`, каждый отклоняется, если не совпадает с SHA-256, встроенным в Eidos; .NET 10 SDK, всегда с `builds.dotnet.microsoft.com` и проверяемый так же; и `winetricks` для остальных prerequisites (.NET Framework 4.8, XACT, .NET 6 и 7), который скачивает то, что устанавливает, с серверов Microsoft и других узлов, которыми пользуется winetricks. [Заявление Microsoft о конфиденциальности](https://www.microsoft.com/en-us/privacy/privacystatement) |
| Журналы сессий | хранятся | `~/.local/share/Colony/Eidos/logs/`, права 0600: десять сессий на инстанцию, удаляются через 30 дней. Ваша домашняя папка записывается как `~`, а имя пользователя как `<user>`, так что журнал можно вставить в issue как есть. Они никогда не покидают вашу машину, если вы сами их не отправите. |
| Записи запусков | хранятся | `<instance>/logs/sessions/`: для каждого запуска игры или инструмента - профиль, включённые моды с их версиями и идентификаторами файлов Nexus, порядок плагинов, контрольная сумма каждого INI профиля, версии игры и Eidos, код выхода и сохранения, которые создал запуск. Хранятся 50 новейших, их читает `eidos sessions`, а `eidos pack` их исключает. Они остаются на вашей машине. |
| Отчёты об обновлениях | хранятся | `<instance>/logs/updates/<mod>.json`: что последнее обновление или Replace изменило в папке этого мода. `eidos pack` их исключает. |
| Ярлыки | хранятся | `install.sh` записывает `eidos.desktop` и его значки в `~/.local/share`; созданный вами ярлык инструмента или профиля попадает в `~/.local/share/applications`. |
| Уведомления рабочего стола | ни то, ни другое | По умолчанию выключены. Когда включены, идут в службу уведомлений вашего рабочего стола по D-Bus (`org.freedesktop.Notifications`) и называют завершившуюся задачу. |
| Открываемые ссылки | ни то, ни другое | Страницы модов и другие ссылки открываются в вашем собственном браузере через `xdg-open`. |
| Расширения | ни то, ни другое | Установленные вами [расширения](docs/guide/extensions.md) работают как самостоятельные программы на вашей машине. Эта таблица не описывает, что они делают. |

## Лицензия

Исходный код самого Eidos распространяется под GPL-3.0-or-later; см.
[LICENSE](../../../LICENSE). Следующие части распространяются под GPL-3.0 без
варианта «or later»:

- переводы скриптов OMOD в `eidos-install`; см.
  [сведения об исходных авторах](../../../crates/eidos-install/src/install/omod/known_handlers/UPSTREAM.md);
- вспомогательная программа `eidos-nif-preview`, построенная на встроенной
  библиотеке nifly; см. [лицензии и сведения об авторах её компонентов](../../../crates/eidos-nif-preview/UPSTREAM.md);
- крейты `esplugin` и `libloadorder`, с которыми компонуется код порядка
  загрузки и которые объявляют `GPL-3.0`.

Остальные крейты Rust в бинарных файлах сохраняют собственные лицензии (MIT,
Apache-2.0, BSD и подобные). Набор релиза несёт их уведомления в
`licenses/crates/` вместе с указателем всех крейтов и их лицензий.

Бинарные файлы также содержат восемь распространяемых DLL DirectX от самой
Microsoft (`d3dcompiler_47`, `d3dcompiler_43`, `d3dx9_43` и `d3dx11_43`, 32- и
64-разрядные), хранящихся в сжатом gzip виде (7,9 МБ вместо 17,9 МБ). Eidos
распаковывает их в префикс игры, когда они нужны моду или инструменту. На них
по-прежнему распространяются условия распространения Microsoft; см. их
[происхождение](../../../crates/eidos-gamefeatures/assets/PROVENANCE.md).

Набор релиза также несёт в `runtimes/` установщики Visual C++ 2015-2022, установщик
.NET 8 Desktop Runtime и zip среды .NET 10 в том виде, в каком их публикует Microsoft.
Их условия лежат в `licenses/microsoft-runtimes/` (`vc_redist.txt`, `dotnet.txt`).

### Благодарности

- [ModOrganizer2](https://github.com/ModOrganizer2/modorganizer) и
  [usvfs](https://github.com/ModOrganizer2/usvfs): Eidos повторяет их поведение,
  а его совместимость с MO2 сверялась с их исходным кодом
- [LOOT](https://loot.github.io/): движок сортировки, через libloot
- [Fluorine-Manager](https://github.com/SulfurNitride/Fluorine-Manager),
  [Limo](https://github.com/limo-app/limo) и другие менеджеры для Linux:
  [project/landscape.md](../../../docs/project/landscape.md) (на английском)
  сравнивает Eidos с каждым из них
