<!-- eidos-i18n: source=README.md sha=38e5a9b2ca920843d915c64d86cd6b89d8719221 -->

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/brand/png/eidos-logo-1024.png">
  <img src="../../../assets/brand/png/eidos-logo-light-1024.png" alt="Logo Eidosu: písmeno E s přerušenými čarami vedle prázdného kosočtverce" width="280">
</picture>

# Eidos

Nativní linuxový správce módů, který funguje jako Mod
Organizer 2 a nikdy nezapisuje do vaší složky hry.

[![Latest release](https://img.shields.io/github/v/release/Project-Colony/Eidos?label=release&color=801f2c)](https://github.com/Project-Colony/Eidos/releases/latest)
[![CI](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-801f2c)](../../../LICENSE)
[![Platform: Linux](https://img.shields.io/badge/platform-linux-801f2c)](#instalace)
[![Colony app: system](https://img.shields.io/badge/Colony-system-801f2c)](https://github.com/Project-Colony/Colony)

[Instalace](#instalace) | [Parametry spuštění ve Steamu](#parametry-spuštění-ve-steamu) | [Podporované hry](#podporované-hry) | [Dokumentace](docs/README.md) | [Překlady](#překlady) | [Soukromí](#soukromí) | [Vydání](https://github.com/Project-Colony/Eidos/releases)

</div>

Na Linuxu běží Mod Organizer 2 pod Wine. Limo zapisuje odkazy do složky hry a
Fluorine-Manager připojuje pohled na vaše módy, který vidí každý program v systému.
Eidos je nativní program, který pro každé spuštění sestaví sloučený pohled na vaše
módy: připojení FUSE uvnitř jmenného prostoru připojení, který vidí jen procesy
hry. Nic se nekopíruje do složky hry, takže po pádu není co uklízet. Eidos má
definice her pro Skyrim, Fallout, Oblivion, Morrowind, Starfield a Enderal a také
pro Stellar Blade, Stardew Valley, 7 Days to Die a Crimson Desert.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/screenshots/main-window.png">
  <img src="../../../assets/screenshots/main-window-light.png" alt="Hlavní okno Eidosu na instanci Skyrim Special Edition. Vlevo: seznam módů v pořadí priority, seskupený pod barevnými oddělovači Essentials, User Interface a Gameplay, s řádkem Overwrite dole. Vpravo: záložka Plugins s pořadím načítání, indexem módu každého pluginu a tlačítkem Sort with LOOT." width="100%">
</picture>

> [!NOTE]
> Autor hraje Skyrim SE přes Eidos denně, se SKSE, preloadery script extenderu,
> Creation Clubem, pořadím načítání řazeným LOOTem a uloženými pozicemi po
> profilech. Zatím je to jediná rodina her ověřená skutečným hraním. Dalších deset
> her od Bethesdy a čtyři další jsou zapojeny a potřebují testery (viz
> [Podporované hry](#podporované-hry)). Výsledky z těchto her patří do
> [issue trackeru](https://github.com/Project-Colony/Eidos/issues).

## Proč Eidos

- Sloučený pohled žije v soukromém jmenném prostoru připojení, který vidí jen strom
  procesů hry. Ostatní programy, i druhá hra, vidí skutečnou složku hry. Když hra
  skončí nebo je zabita, nebo stroji vypadne napájení, jmenný prostor zmizí spolu
  se svými procesy.
- Každý profil má vlastní `modlist.txt`, `plugins.txt`, `loadorder.txt`, INI
  soubory a uložené pozice nad jednou složkou `mods/`, kterou sdílejí všechny
  profily. Při spuštění se soubory pluginů a složka uložených pozic profilu
  připojí vazbou přes vlastní cesty hry, takže přepnutí profilu přepne pořadí
  načítání i uložené pozice najednou.
- Eidos neinstaluje žádného pomocníka setuid ani systémový démon a nepotřebuje
  `sudo setcap` ani úpravu `/etc/fuse.conf`. Démon FUSE běží jako váš uživatel po
  dobu jednoho spuštění a skončí s hrou.
- Před každým během Eidos uloží snímek pořadí načítání. Když pád poškodí
  `plugins.txt`, záložka Diagnostics ho se snímkem porovná a
  *Restore the pre-session order* vrátí staré pořadí. Když hra zanechá
  `plugins.txt` se všemi pluginy vypnutými, Eidos zachová pořadí načítání profilu
  a ukáže proč.
- *Test run* spustí hru s módy profilu, bez módů, nebo jen s vybranými zapnutými
  módy a jejich mastery. Uložené pozice, změny INI, stav pluginů, výstup do
  Overwrite a logy z toho běhu jdou do `<instance>/test-run/` a když hra skončí,
  každou skupinu ponecháte nebo zahodíte. Zápisy mimo ně, například do registru
  Wine, se nepřesměrovávají
  ([Testovací běhy](docs/guide/usage.md#testovací-běhy)).
- Eidos indexuje vrstvy jen pro čtení jednou při připojení, takže nalezení souboru
  je jedno hledání v hash tabulce místo kontroly v každé složce módu. Na skutečné
  instanci Skyrimu SE hrané normálně to zkrátilo načítání uložené pozice z asi 20
  sekund na 6 až 7 a čtení adresářů v jednom sezení snížilo z 5,6 milionu na 335
  tisíc ([internals/performance.md](../../../docs/internals/performance.md)).

### Jak si stojí ve srovnání

| | Eidos | MO2 přes Wine | Fluorine-Manager | Limo / nasazení přes odkazy |
|---|---|---|---|---|
| Správce běží nativně | ano | ne, aplikace Windows ve Wine | ano (port do Qt) | ano |
| Složka hry nedotčená | ano, vždy | ano | ano | ne, zapisují se do ní odkazy |
| Sloučený pohled viditelný pro | jen hru | jen hru | celý systém | neuplatňuje se |
| Nutný úklid po pádu | žádný | žádný | obnova po mrtvém připojení | ruční zrušení nasazení |
| Root módy (ENB, preloadery) | ano, nativně | vyžaduje plugin | vyžaduje plugin | částečně |
| Vyžadovaná oprávnění | žádná | žádná | úprava `/etc/fuse.conf` | žádná |

[project/landscape.md](../../../docs/project/landscape.md) má delší tabulku se
všemi linuxovými přístupy.

## Funguje jako Mod Organizer 2

Hlavní okno má dvoupanelové rozvržení MO2. Seznam módů vlevo je v pořadí priority:
mód níž v seznamu vyhrává své konflikty souborů nad módy nad ním. Řádek Overwrite
dole vyhrává nad všemi. Drží soubory, které hra a vaše nástroje zapíšou skrz
sloučený pohled. Pravý panel má záložku Plugins s pořadím načítání a záložky Data,
Conflicts, Overwrite, Archives, Saves, Downloads a Diagnostics. Profily,
oddělovače, kategorie a průvodce prvním spuštěním fungují jako v MO2.

Eidos čte a zapisuje vlastní soubory MO2, takže sestava z MO2 se přenese:

- Seznam Wabbajack nainstalovaný přes CLF3 nebo Jackify, nebo jiná instance MO2,
  se otevře jako přenosná instance Eidosu. Eidos přečte její složku `mods/`, každý
  `profiles/<name>/modlist.txt` a seznamy pluginů a ponechá její
  `ModOrganizer.ini`.
- Eidos upravuje `meta.ini` módu na místě a každý klíč, který nemění, zachová bajt
  po bajtu, takže verze, id na Nexusu, kategorie a schválení z MO2 se vrátí beze
  změny.
- Skrytý soubor dostane příponu `.mohidden` jako v MO2, katalog kategorií tvoří
  soubory MO2 `categories.dat` a `nexuscatmap.dat` a každé stažení z Nexusu
  dostane vedle sebe soubor `.meta` ve formátu MO2.
- *Import from MO2* v nabídce profilu převezme pořadí módů a pořadí načítání
  profilu MO2 (v terminálu `eidos import <game> <mo2-profile>`).
  *Import from ModOrganizer.ini* v dialogu Executables přidá nástroje seznamu
  Wabbajack nebo instance MO2 (`eidos tool <game> import-mo2 --write`).
  `eidos export` zapisuje formát CSV z MO2.

## Spuštění krok za krokem

```mermaid
flowchart TB
    accTitle: Jak funguje spuštění přes Eidos
    accDescr: Obchod spustí eidos-gui, které spustí eidos play. eidos play vytvoří soukromý jmenný prostor připojení, který na cestě Data hry drží sjednocení FUSE z Overwrite, módů a vlastní složky Data hry. Hra čte sloučený pohled a její zápisy končí v Overwrite. Ostatní programy vidí jen skutečnou složku hry, do které se nikdy nezapisuje.

    STORE["Steam, Heroic nebo Legendary<br/>eidos-gui %command% nebo obal"]
    GUI["eidos-gui<br/>okno, nic nepřipojuje"]
    CLI["eidos play<br/>připojí, spustí hru, odpojí"]

    subgraph NS["Soukromý jmenný prostor připojení, jeden na spuštění"]
        subgraph STACK["Sjednocení Data, nejvyšší vrstva první"]
            OW["Overwrite<br/>zapisovatelná vrstva"]
            MODS["Zapnuté módy<br/>podle priority, horní vyhrává"]
            BASE["Data hry<br/>nejnižší vrstva"]
        end
        VIEW["Sloučený pohled<br/>FUSE, na vlastní cestě Data hry"]
        GAME["Proton a hra"]
    end

    DISK[("Složka hry na disku<br/>nikdy se do ní nezapisuje")]
    OTHER["Ostatní programy<br/>správce souborů, zálohy, druhá hra"]

    STORE --> GUI
    GUI -->|Run| CLI
    CLI -->|vytvoří| NS
    OW ~~~ MODS ~~~ BASE
    STACK --> VIEW
    VIEW -->|poskytuje| GAME
    GAME -.->|nové a změněné soubory| OW
    DISK -.->|připojení vazbou| BASE
    OTHER -->|vidí jen| DISK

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

Vínové rámečky jsou části Eidosu. Overwrite s měděným okrajem je jediná
zapisovatelná vrstva.

1. Obchod spustí `eidos-gui` s příkazem hry: Steam přes parametr spuštění hry,
   Heroic nebo Legendary přes Eidos nastavený jako obal hry. Zatím se nic
   nepřipojuje.
2. *Run* spustí `eidos play`, který vytvoří soukromý jmenný prostor připojení.
3. Uvnitř něj `eidos play` připojí vazbou skutečnou složku Data hry do instance
   jako nejnižší vrstvu a připojí sloučený pohled na vlastní cestu Data hry:
   zapnuté módy nad složkou Data v pořadí priority a Overwrite navrchu jako
   jedinou zapisovatelnou vrstvu.
4. Uložené pozice a soubory pluginů profilu se připojí vazbou přes cesty hry.
   Druhé sjednocení pokryje kořen hry, když to root módy potřebují.
5. Proton a hra se spustí uvnitř jmenného prostoru, z příkazu, který předal
   obchod. Eidos nikdy nespouští hru přes Proton sám. Když hra skončí, jmenný
   prostor a jeho připojení zmizí s ní.

[internals/architecture.md](../../../docs/internals/architecture.md) vysvětluje
návrh a proč používá FUSE.

## Co umí

<table>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/conflicts-pane.png" width="100%" alt="Záložka Conflicts: sedm konfliktních módů s tím, kolik ze svých sporných souborů každý vyhrává, pak osm sporných souborů textur vybraného módu Skyrim 202X, každý označený jako vyhraný nebo prohraný proti Cathedral Landscapes či Majestic Mountains, a jeden konflikt člena archivu s jeho vítězem"><br><sub>Conflicts: každý sporný soubor a mód, který ho vyhrává</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/executables-dialog.png" width="100%" alt="Dialog Executables s vybraným DynDOLOD: jeho cesta, jeho prerekvizity se třemi DLL přibalenými k Eidosu a nenalezeným .NET 10, Capture output into ponechané na Overwrite a tlačítka Pin to top, Hide from picker a Desktop shortcut"><br><sub>Executables: prerekvizity nástroje a kam jde jeho výstup</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/data-pane.png" width="100%" alt="Záložka Data: sloučená složka Data jako strom, s módem nebo Overwrite, který dodává každou složku a soubor, a tlačítky Reveal, View a Hide na každém řádku"><br><sub>Data: sloučený pohled jako strom a mód, ze kterého pochází každý soubor</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/diagnostics-pane.png" width="100%" alt="Záložka Diagnostics bez nalezených problémů: karty pro soubory hry s tlačítkem Freeze this version, velikost okna, FUSE passthrough, devět pluginů, jejichž limity záznamů nešlo zkontrolovat, mastery, vygenerované soubory ponechané v Overwrite, verzi Protonu s tlačítkem Rebuild prefix, archiv, který nenačítá žádný plugin, a osm pluginů script extenderu, které se načetly"><br><sub>Diagnostics: co se kontroluje před během a po něm</sub></td>
  </tr>
  <tr>
    <td colspan="2" valign="top"><img src="../../../assets/screenshots/fomod-installer-top.jpg" width="100%" alt="Instalátor FOMOD v kroku 1 ze 2: volba textur 1K, 2K nebo 4K, dva volitelné doplňky, náhled vybrané možnosti a její popis"><br><sub>Instalátor FOMOD s obrázkem a popisem možnosti</sub></td>
  </tr>
</table>

### Módy a pluginy

- Eidos instaluje jednoduché archivy, průvodce FOMOD, balíčky BAIN z Wrye Bash,
  kontejnery OMOD s podporovanými skripty OBMM a vše ostatní přes ruční výběr.
  Přeinstalace nebo aktualizace módu FOMOD otevře průvodce s odpověďmi z jeho
  poslední instalace.
- Root módy (preloadery script extenderu, ENB, Engine Fixes) fungují bez pluginu
  Root Builder.
- Pořadí načítání má vestavěné řazení LOOTem, indexy módů tak, jak je počítá hra,
  varování na chybějící mastery a váš obsah z DLC a Creation Clubu jako
  nespravované řádky. Pluginy, které LOOT označí jako špinavé, čistí
  QuickAutoClean z xEditu do módu `Cleaned plugins`, nikdy na místě.
- Ctrl+Z a Ctrl+Shift+Z vracejí a opakují změny seznamu módů a pořadí načítání.
  U uložených pozic Skyrimu a Falloutu 4 se vypnutí nebo odebrání módu, který
  používá jedna ze tří nejnovějších pozic profilu, nejdřív zeptá a jmenuje
  pluginy.

Sloupce, filtry a gesta myši seznamu módů popisuje
[usage.md](docs/guide/usage.md#seznam-módů) a každou záložku okna oddíl
[Záložky](docs/guide/usage.md#záložky).

### Instance a profily

- Instance je globální, držená pod `~/.local/share/Colony/Eidos/instances/`, nebo
  přenosná: samostatná složka, kterou můžete dát kamkoli a přesouvat, jako
  přenosné instance MO2. Okno, spuštění ze Steamu i každý příkaz CLI používají tu,
  kterou jste použili naposledy, a každý příkaz bere místo identifikátoru hry
  složku instance
  ([usage.md](docs/guide/usage.md#instance-globální-a-přenosné)).
- Uložené pozice patří profilu. U pozic Skyrimu a Falloutu 4 Eidos porovná každou
  pozici s vašimi současnými pluginy a nabídne tlačítko, které zapne, co
  potřebuje. Po každém sezení se nejnovější pozice zkopírují zpět do prefixu pro
  Steam Cloud.
- Instance může spouštět hru z kopie její složky: z vlastní kopie seznamu
  Wabbajack, nebo z té, kterou vytvoří *Freeze this version*, takže aktualizace
  obchodu nemění soubory, ze kterých hra běží
  ([usage.md](docs/guide/usage.md#soubory-hry-instalace-z-obchodu-nebo-kopie)).
- Profil může nést proměnné spuštění a obaly pro běhy své hry a nástrojů a
  *Backups* drží body obnovy jeho seznamu módů, pořadí načítání a INI.
  `eidos sessions` vypíše zaznamenané běhy a porovná jeden se současným stavem.
- Eidos 1.18.4 a starší držel své soubory v `~/.config/eidos/`,
  `~/.local/share/eidos/` a `~/.local/state/`. První spuštění novější verze je
  přenese do složek Colony uvedených v oddílu [Soukromí](#soukromí)
  ([internals/paths.md](../../../docs/internals/paths.md#moving-off-the-old-layout)).

### Nexus

- Po přihlášení k Nexusu ve vašem prohlížeči Eidos přijímá odkazy Mod Manager
  Download z webu, kontroluje aktualizace a zobrazuje autory.
  `eidos nxm --register`, který za vás spustí `install.sh`, udělá z Eidosu
  obsluhu `nxm://`.
- Aktualizace sleduje řetězec nástupců, který autor nastavil na Nexusu, a nahradí
  složku módu novým souborem; záloha starého se nabídne. Mód si ponechá prioritu a
  stav zapnutí a odpovědi FOMOD uložené při instalaci se přehrají.
- Kolekce se instalují podle svých receptů, s obnovitelným průběhem a zprávou o
  krocích, které Eidos nepodporuje. Na bezplatném účtu Eidos postupně otevře
  stránku na Nexusu pro každý chybějící povinný soubor a vy stisknete tlačítko
  stažení na stránce
  ([usage.md](docs/guide/usage.md#instalace-kolekce-z-nexusu)).
- *Offline mode* (Preferences, Nexus) zastaví přístup k Nexusu a denní kontrolu
  vydání.

### Nástroje

- xEdit, BodySlide, DynDOLOD a další modderské nástroje běží skrz sloučený pohled
  uvnitř prefixu Wine hry (prefix Proton ze Steamu, nebo ten, který nastavil
  Heroic). Co zapíšou, přistane v Overwrite, a *Create mod...* to přesune do
  nového módu.
- U Skyrimu SE Eidos najde SSEEdit, SSEEdit QuickAutoClean, PGPatcher, Pandora,
  Nemesis, FNIS, BodySlide, DynDOLOD, TexGen, xLODGen, Synthesis a BethINI Pie ve
  složce hry, uvnitř módu nebo ve složce s nástroji, kterou držíte vedle svých
  her, každý s runtimy, které potřebuje. Ostatní hry mají vlastní seznam.
- Nic se nestahuje, dokud neinstalujete prerekvizity nástroje. Balík vydání nese
  instalátory Visual C++ 2015-2022 a .NET 8 Desktop Runtime od Microsoftu a
  runtime .NET 10. Bez balíku Eidos stáhne tytéž soubory od Microsoftu a každý
  ověří proti SHA-256 zabudovanému v Eidosu.

Nastavení, runtimy a výstup každého nástroje popisuje
[guide/tools.md](docs/guide/tools.md).

### Diagnostika

Záložka Diagnostics vypisuje chybějící mastery, archivy, které nenačítá žádný
plugin, rozejití seznamu módů a poškozené pořadí načítání a po běhu pluginy, které
log script extenderu uvádí jako načtené. Další karty kontrolují script extender
proti verzi hry, parametr spuštění ve Steamu, verzi Protonu,
`PROTON_ENABLE_NVAPI` pro DLSS, `enblocal.ini`, `vm.max_map_count` a log pádu z
posledního sezení; všechny karty vypisuje
[troubleshooting.md](docs/guide/troubleshooting.md#karty-health).

*Find the mod behind a problem* opakuje testovací běhy vždy s polovinou
podezřelých, takže 200 podezřelých zabere asi 8 běhů
([usage.md](docs/guide/usage.md#hledání-módu-za-problémem)).
`eidos check <instance> [--json]` spustí kontroly, které nepotřebují okno, a při
nalezení problému skončí kódem 1. *Copy report* zkopíruje zprávu s vaší domovskou
složkou zapsanou jako `~` a uživatelským jménem jako `<user>` a *Save tree* v
záložce Data zapíše sloučený strom Data se zdrojem každého souboru, zakrytý
stejným způsobem.

## Podporované hry

| Hra | Stav | Poznámky |
|---|---|---|
| Skyrim Special Edition a Anniversary Edition | hraje se denně | SKSE, preloadery, Creation Club, LOOT |
| Fallout 4 | zapojeno od začátku do konce, potřebuje testery | F4SE se podsune automaticky, invalidace archivů, pořadí načítání s hvězdičkami, LOOT, uložené pozice `.fos` ([guide/fallout4.md](docs/guide/fallout4.md)) |
| Skyrim LE, Skyrim VR, Enderal SE, Fallout 4 VR, Starfield | zapojeno, potřebují testery | |
| Fallout 3, Fallout NV, Oblivion, Morrowind | zapojeno, potřebují testery | hra řadí pluginy podle data souboru; Eidos nastavuje data jen uvnitř připojení, jedno pořadí na profil |
| Stellar Blade | zapojeno, potřebuje testery | módy Unreal `.pak` v `~mods` |
| Stardew Valley | zapojeno, potřebuje testery | módy SMAPI, se SMAPI nainstalovaným zvlášť; jen verze pro Windows pod Protonem |
| 7 Days to Die | zapojeno, potřebuje testery | složky `Mods/` vedle hry |
| Crimson Desert | zapojeno, potřebuje testery | jen módy s kódem (ASI, ReShade, loader DLL v `bin64`); datové módy PAZ se nepodporují |

Hra je jeden soubor TOML a ten váš může jít do `~/.config/Colony/Eidos/games/` bez
nového sestavení
([internals/adding-games.md](../../../docs/internals/adding-games.md)).

## Instalace

Potřebujete:

- Linux x86_64. Binární soubory vydání potřebují glibc 2.39 nebo novější.
- FUSE 3: `fusermount3` ve vašem `PATH` a `/dev/fuse`, který váš uživatel může
  otevřít.
- Binárku 7-Zip (`7z`, `7zz` nebo `7za`) pro archivy s módy.
- Hru pod Protonem, kterou její obchod jednou spustil, aby existoval její prefix
  Wine. Eidos najde kopii ze Steamu u každé hry v oddílu
  [Podporované hry](#podporované-hry). Najde také kopie Skyrimu SE z GOG a Epicu,
  kopie Falloutu 3 a Falloutu: New Vegas z Epicu a kopii Stardew Valley z GOG,
  které běží přes Heroic nebo Legendary.
- Neprivilegované uživatelské jmenné prostory. Když je blokuje nastavení jádra
  (`kernel.unprivileged_userns_clone=0`, `user.max_user_namespaces=0` nebo
  `kernel.apparmor_restrict_unprivileged_userns=1` z AppArmoru), chyba při
  spuštění ho pojmenuje a uvede příkaz `sudo sysctl`, který ho změní.

Potom:

1. Nainstalujte Eidos z Colony, nebo stáhněte `eidos-linux-bundle.tar.gz` z
   [posledního vydání](https://github.com/Project-Colony/Eidos/releases/latest),
   rozbalte ho a spusťte `./install.sh` (viz
   [Přímé stažení binárních souborů](#přímé-stažení-binárních-souborů)).
2. Ve Steamu klikněte na hru pravým tlačítkem, otevřete Properties a nastavte její
   Launch Options na absolutní cestu k Eidosu následovanou `%command%`, jak
   ukazuje tabulka níže.
3. Stiskněte Play. Eidos se otevře na instanci té hry. Nainstalujte módy, seřaďte
   je LOOTem a pak stiskněte *Run*, aby se hra spustila skrz sloučený pohled.

| Sestava | Parametr spuštění nebo obal | Návod |
|---|---|---|
| Colony | `~/.local/share/Colony/apps/Eidos/eidos-linux %command%` | [Přes Colony](docs/guide/install.md#přes-colony) |
| Balík vydání | `~/.local/bin/eidos-gui %command%`, nebo `/usr/local/bin/eidos-gui %command%` po `./install.sh --system` | [Balík vydání](docs/guide/install.md#balík-vydání) |
| Balíček pro Arch | `/usr/bin/eidos-gui %command%` | [Arch](docs/guide/install.md#arch) |
| Sestavení ze zdrojů přes `just install` | `~/.local/bin/eidos-gui %command%` | [Ze zdrojových kódů](docs/guide/install.md#ze-zdrojových-kódů) |
| Heroic, pro kopie z GOG a Epicu výše | V nastavení hry v Heroicu obal s absolutní cestou k `eidos-gui` (nebo `eidos-linux`) jako spustitelným souborem a bez argumentů | [Spuštění hry](docs/guide/usage.md#spuštění-hry) |
| Samotný Legendary | `wrapper =` a absolutní cesta k `eidos-gui` (nebo `eidos-linux`) v oddílu `[<app>]` hry v `~/.config/legendary/config.ini`, nebo v `[default]` | [Spuštění hry](docs/guide/usage.md#spuštění-hry) |

### Přes Colony (doporučeno)

Vyhledejte Eidos v [Colony](https://github.com/Project-Colony/Colony) a
nainstalujte ho. Aktualizace přicházejí přes spouštěč. Colony nainstaluje jediný
soubor, `eidos-linux`: okno, a zároveň příkazovou řádku `eidos`, když je zavolán
přes odkaz pojmenovaný `eidos`. Ten soubor nenese ani pomocný program pro náhled
modelů NIF, ani runtimy Microsoftu z balíku vydání. Bez pomocného programu panel
náhledu ukáže upozornění a všechno ostatní funguje a Eidos stáhne runtime od
Microsoftu, když instalujete prerekvizity nástroje. Odkaz `eidos` a obsluhu
stahování z Nexusu vysvětluje [install.md](docs/guide/install.md#přes-colony).

### Arch Linux

Eidos není v AUR. Z klonu tohoto repozitáře PKGBUILD sestaví aktuální `main` jako
balíček `eidos-git`:

```bash
cd packaging && makepkg -si
```

Nainstaluje `eidos`, `eidos-gui`, `eidos-nif-preview`, `eidos-fuse` a
`eidos-launch` do `/usr/bin`, se systémovou obsluhou `nxm://`, položkou na ploše a
ikonami, a závisí na `fuse3`, `7zip` a `xdg-utils`. Nenese složku `runtimes/`,
takže runtimy Microsoftu se stáhnou, až je nástroj bude potřebovat. Pro
aktualizaci spusťte `makepkg -si` znovu.

### Přímé stažení binárních souborů

Stáhněte si soubor z
[posledního vydání](https://github.com/Project-Colony/Eidos/releases/latest):

| Soubor | Co to je |
|---|---|
| `eidos-linux` | celý program v jednom souboru, tak jak jej instaluje Colony |
| `eidos-linux-bundle.tar.gz` | `eidos`, `eidos-gui`, pomocný program pro náhled NIF, instalátory Visual C++ 2015-2022 a .NET 8 Desktop Runtime a runtime .NET 10, ikony, oznámení o licencích a instalátor, který zaregistruje položku na ploše a obsluhu stahování z Nexusu |

Nejdřív stažený soubor ověřte, jak ukazují
[zásady podepisování kódu](#zásady-podepisování-kódu), potom:

```bash
tar xzf eidos-linux-bundle.tar.gz
cd eidos-linux-bundle
./install.sh
```

Instalátor umístí binárky do `~/.local/bin` bez sudo a zkopíruje `runtimes/` z
balíku do `~/.local/share/Colony/Eidos/runtimes`. Jeho volby (`--system`,
`--bindir DIR`, `--from DIR` a `--cap` pro experimentální FUSE passthrough)
popisuje [install.md](docs/guide/install.md#balík-vydání).

Eidos se neaktualizuje sám. Pro aktualizaci spusťte `install.sh` z nového balíku
(ostatní cesty uvádí [Aktualizace](docs/guide/install.md#aktualizace)). Když vyjde
novější vydání, za Help v řádku nabídek se objeví odkaz na jeho poznámky k
vydání; kdy Eidos kontroluje, říká řádek Kontrola vydání v oddílu
[Soukromí](#soukromí).

### Sestavení ze zdrojových kódů

```bash
git clone https://github.com/Project-Colony/Eidos && cd Eidos
just build
just install
```

Vyžaduje Rust 1.100 nebo novější, plus `just`, CMake 3.20+ a překladač C++17 pro
pomocný program náhledu NIF. `just build` používá profil release s jednou codegen
jednotkou a fat LTO a `just profile=dev build` se kompiluje rychleji. Časy
sestavení, velikosti binárek a příkazy bez `just` uvádí
[install.md](docs/guide/install.md#ze-zdrojových-kódů).

### Parametry spuštění ve Steamu

Eidos běží jako spouštěcí příkaz hry, a právě tak stihne připojit dřív, než se hra
spustí. Většina sestav potřebuje jen tento řádek:

```
~/.local/bin/eidos-gui %command%
```

> [!IMPORTANT]
> Steam nečte váš `PATH`. Napište absolutní cestu ke své instalaci, jak ji uvádí
> tabulka v oddílu [Instalace](#instalace). Z Colony je to
> `~/.local/share/Colony/apps/Eidos/eidos-linux`.

Když Eidos otevřete sami místo stisknutí Play, *Run* předá hru jejímu obchodu:
spustí `steam -applaunch <appid>`, otevře odkaz `heroic://launch` nebo spustí
`legendary launch <app>`. Obchod pak použije parametr spuštění nebo obal a spustí
Eidos znovu a v tom okně stisknete *Run*. Když nastavení obchodu chybí, *Run*
nespustí nic a ukáže, které nastavení přidat. Se zapnutým
*Start the game at once when a store opens Eidos* (Preferences, ve výchozím stavu
vypnuto) Eidos spustí kontroly Diagnostics a spustí hru bez zobrazení okna, když
nic nepotřebuje pozornost.

Proměnné prostředí patří před tento řádek. Můžete je kombinovat.

| Chcete | Dejte před řádek |
|---|---|
| DLSS s Community Shaders | `PROTON_ENABLE_NVAPI=1`. Bez ní se DLSS nespustí a žádná chyba se neobjeví; kompletní seznam je v [guide/graphics.md](docs/guide/graphics.md) |
| počítadlo FPS na obrazovce | `DXVK_HUD=fps` |
| interpolaci snímků na úrovni ovladače bez módu (RTX 40/50) | `NVPRESENT_ENABLE_SMOOTH_MOTION=1`, nikdy zároveň s vlastní generací snímků z Community Shaders |
| podrobné logy pro hlášení chyby | `EIDOS_LOG=debug` (logy relací přistanou v `~/.local/share/Colony/Eidos/logs/`) |
| toto spuštění připnuté k jedné přenosné instanci | `EIDOS_INSTANCE=/path/to/folder`. Bez ní Eidos otevře instanci, kterou jste použili naposledy |
| okno pro jedno spuštění, když je zapnuté *Start the game at once* | `EIDOS_WINDOW=1` |

Pro Community Shaders s DLSS a generací snímků vypadá řádek takto:

```
PROTON_ENABLE_NVAPI=1 ~/.local/bin/eidos-gui %command%
```

Tytéž proměnné mohou místo toho jít do proměnných spuštění profilu, což je drží po
profilech a uplatní je i u běhů nástrojů
([usage.md](docs/guide/usage.md#proměnné-a-obaly-pro-profil)). Ladicí přepínače
připojení (`EIDOS_FUSE_STATS`, `EIDOS_FUSE_THREADS`, `EIDOS_FUSE_TRACE` a
přepínače pro bisekci cache a indexu) jsou v
[troubleshooting.md](docs/guide/troubleshooting.md#diagnostika-vfs) a
`EIDOS_FUSE_PASSTHROUGH` popisuje
[Proč je passthrough ve výchozím stavu vypnutý](docs/guide/troubleshooting.md#proč-je-passthrough-ve-výchozím-stavu-vypnutý).

## Dokumentace

Všechno je v [docs/](docs/README.md), seřazené podle toho, kdo čte, v
[docs/README.md](docs/README.md). Stránky, které potřebuje většina lidí:

| Dokument | Co pokrývá |
|---|---|
| [guide/install.md](docs/guide/install.md) | jak dostat Eidos na váš stroj a nasměrovat na něj Steam |
| [guide/usage.md](docs/guide/usage.md) | příkazová řádka a GUI od začátku do konce |
| [guide/tools.md](docs/guide/tools.md) | xEdit, BodySlide, DynDOLOD: jak je přidat a runtimy, které vybere jejich název |
| [guide/fallout4.md](docs/guide/fallout4.md) | Fallout 4: proč nepotřebuje žádný trik při spuštění, větve verzí, pád s troskami zbraní na NVIDIA |
| [guide/graphics.md](docs/guide/graphics.md) | Community Shaders, DLSS a generace snímků: parametr spuštění a nastavení, která je zastaví bez chyby |
| [guide/troubleshooting.md](docs/guide/troubleshooting.md) | když něco vypadá špatně: přepínače, počítadla, známé problémy |

Bezpečnostní politiku a postup nahlášení zranitelnosti obsahuje
[SECURITY.md](../../../SECURITY.md).

## Překlady

Stránky, které hráč potřebuje, jsou přeložené do 15 jazyků. Kanonická je
angličtina: když s ní překlad nesouhlasí, pravdu má anglický soubor.

[Français](../fr/README.md) | [Русский](../ru/README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | [Português (BR)](../pt-BR/README.md) | [简体中文](../zh-CN/README.md) | [Polski](../pl/README.md) | [Italiano](../it/README.md) | [Українська](../uk/README.md) | [日本語](../ja/README.md) | [繁體中文](../zh-TW/README.md) | [Čeština](README.md) | [한국어](../ko/README.md) | [Türkçe](../tr/README.md) | [Nederlands](../nl/README.md)

Všechno ostatní je anglicky: `docs/internals/`, `docs/project/`, `CHANGELOG.md` a
`SECURITY.md`. Každý překlad nese hash anglického souboru, ze kterého vznikl, a CI
selhává, dokud se zastaralý překlad neaktualizuje a znovu neoznačí
([internals/contributing.md](../../../docs/internals/contributing.md#build-and-test)).

## Zásady podepisování kódu

Každý soubor vydání podepisuje organizace Project Colony v CI, nikdy na stroji
vývojáře. Vedle každého souboru na stránce vydání:

| Soubor | Co to je |
|---|---|
| `<asset>.sig` | podpis ed25519 nad souborem, vytvořený klíčem vydání organizace |
| `<asset>.meta` | tři řádky, které soubor svazují s jeho názvem, jeho sha256 a verzí vydání |
| `<asset>.meta.sig` | podpis ed25519 nad `.meta` |

Soukromý klíč je tajemství organizace, které používá jen sdílený
[workflow sign-and-publish](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/.github/workflows/sign-and-publish.yml)
v úloze, která nic nesestavuje; úlohy, které kompilují Eidos, jej nikdy nevidí.
Colony před instalací nebo aktualizací Eidosu kontroluje všechny tři soubory a
odmítne vydání starší než to nainstalované. Stažený soubor si ověříte sami pomocí
OpenSSL 3 (tytéž příkazy fungují pro každý soubor):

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

Jak se vydání sestavují, podepisují a zveřejňují:
[design/releases.md](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/design/releases.md#5-signing)
(anglicky).

## Soukromí

Eidos neposílá žádnou telemetrii, žádnou analytiku a žádná hlášení o pádech.
Připojuje se jen k serverům v této tabulce, a to jen kvůli akci, která je u nich
uvedena. Režim Offline (Preferences, Nexus) zastaví každé spojení s Nexusem a denní
kontrolu vydání.

| Data | Uložena, nebo odeslána | Kam a proč |
|---|---|---|
| Předvolby, seznam instancí, definice her a manifesty rozšíření | uložena | `~/.config/Colony/Eidos/` |
| Instance, runtimy nástrojů, logy relací | uložena | `~/.local/share/Colony/Eidos/`, nebo složka, kterou jste zvolili pro přenosnou instanci |
| Masterlisty LOOT | uložena | `~/.cache/Colony/Eidos/loot/` |
| Kontrola vydání | odeslána | Při startu, nejvýš jednou denně, jeden požadavek na `api.github.com/repos/Project-Colony/Eidos/releases/latest`. Eidos čte jen značku vydání a nic nestahuje. Je ve výchozím stavu zapnutá a v Preferences se vypíná, v režimu Offline se přeskočí a přeskočí se i u kopie nainstalované pod `/usr` mimo `/usr/local`, kterou aktualizuje správce balíčků. [Prohlášení GitHubu o ochraně soukromí](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Přihlášení k Nexusu | odeslána | Přihlášení otevře ve vašem prohlížeči `users.nexusmods.com`, který výsledek předá zpět naslouchači, jejž Eidos otevře na `127.0.0.1` jen pro toto přihlášení. Eidos ho pak vymění za tokeny na `users.nexusmods.com/oauth/token` a stáhne veřejné klíče, kterými je Nexus podepisuje. [Zásady ochrany soukromí Nexus Mods](https://help.nexusmods.com/article/20-privacy-policy) |
| Přihlašovací údaje k Nexusu | uložena | Přístupový a obnovovací token, v `~/.config/Colony/Eidos/nexus.ini` s režimem 0600. Řádek `api_key=`, který tam zapsal starší Eidos, se zachová, ale nikdy se nečte. Můžete ho smazat. |
| Požadavky na Nexus | odeslána | `api.nexusmods.com`, když použijete funkci Nexusu: jméno vašeho účtu a stav premium, podrobnosti o módech a souborech, kontroly aktualizací, kolekce a odkazy ke stažení. Vaše schválení a sledované módy se čtou při každé kontrole aktualizací a zapisují, když stisknete Endorse nebo Track. Požadavky módů, popisy a changelogy a hledání kolekcí jdou na `api.nexusmods.com/v2/graphql`. Každý požadavek nese váš přístupový token a uvádí Eidos a jeho verzi. |
| Stahování z Nexusu | odeslána | Soubory, o které požádáte, z hostitele CDN Nexusu, kterého uvádí odkaz ke stažení, uložené do složky stahování instance s `.meta` ve formátu MO2 vedle každého z nich. |
| Odkazy `nxm://` | uložena | `eidos nxm --register`, který za vás spustí `install.sh`, zapíše `~/.local/share/applications/eidos-nxm.desktop` a přes `xdg-mime` z něj udělá obsluhu `nxm://`, takže tlačítko Mod Manager Download na webu předá svůj odkaz Eidosu. Balíček pro Arch instaluje stejnou položku pro celý systém. |
| Masterlisty LOOT | odeslána | `raw.githubusercontent.com/loot/...`, při prvním řazení LOOTem pro danou hru a kdykoli požádáte o aktualizaci. Nic vašeho se neodesílá. [Prohlášení GitHubu o ochraně soukromí](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Runtimy nástrojů | odeslána | Jen když instalujete prerekvizity nástroje, a jen pro to, co balík vydání nepřibalil (samostatný soubor `eidos-linux` a sestavení ze zdrojů nepřibalují nic): runtime .NET 10 z `builds.dotnet.microsoft.com` a instalátory Visual C++ a .NET 8 z `download.visualstudio.microsoft.com`, každý odmítnutý, pokud neodpovídá SHA-256 zabudovanému v Eidosu; SDK .NET 10, vždy z `builds.dotnet.microsoft.com` a ověřené stejně; a `winetricks` pro ostatní prerekvizity (.NET Framework 4.8, XACT, .NET 6 a 7), který to, co instaluje, stahuje od Microsoftu a z dalších hostitelů, které winetricks používá. [Prohlášení Microsoftu o ochraně osobních údajů](https://www.microsoft.com/en-us/privacy/privacystatement) |
| Logy relací | uložena | `~/.local/share/Colony/Eidos/logs/`, režim 0600: deset relací na instanci, smazané po 30 dnech. Vaše domovská složka se zapisuje jako `~` a vaše uživatelské jméno jako `<user>`, takže log lze vložit do issue tak, jak je. Váš stroj nikdy neopustí, pokud je sami neodešlete. |
| Záznamy běhů | uložena | `<instance>/logs/sessions/`: pro každý běh hry nebo nástroje profil, zapnuté módy s jejich verzemi a id souborů z Nexusu, pořadí pluginů, kontrolní součet každého INI profilu, verze hry a Eidosu, kód ukončení a uložené pozice, které běh vytvořil. Uchovává se 50 nejnovějších, čte je `eidos sessions` a `eidos pack` je vynechává. Zůstávají na vašem stroji. |
| Zprávy o aktualizacích | uložena | `<instance>/logs/updates/<mod>.json`: co poslední aktualizace nebo Replace změnily ve složce toho módu. `eidos pack` je vynechává. |
| Zástupci | uložena | `install.sh` zapíše `eidos.desktop` a jeho ikony pod `~/.local/share`; zástupce nástroje nebo profilu, který vytvoříte, jde do `~/.local/share/applications`. |
| Oznámení na plochu | ani jedno | Ve výchozím stavu vypnuto. Po zapnutí jdou do služby oznámení vaší plochy přes D-Bus (`org.freedesktop.Notifications`) a jmenují úlohu, která skončila. |
| Odkazy, které otevřete | ani jedno | Stránky módů a další odkazy se otevírají ve vašem vlastním prohlížeči přes `xdg-open`. |
| Rozšíření | ani jedno | [Rozšíření](docs/guide/extensions.md), která nainstalujete, běží na vašem stroji jako samostatné programy. Co dělají, tato tabulka nepokrývá. |

## Licence

Původní kód Eidosu je pod licencí GPL-3.0-or-later; viz [LICENSE](../../../LICENSE).
Tyto části jsou pod GPL-3.0 bez možnosti „or later":

- překlady skriptů OMOD v `eidos-install`; viz jejich
  [poděkování původním autorům](../../../crates/eidos-install/src/install/omod/known_handlers/UPSTREAM.md);
- pomocný program `eidos-nif-preview`, postavený na přibalené knihovně nifly; viz
  jeho
  [licence součástí a poděkování autorům](../../../crates/eidos-nif-preview/UPSTREAM.md);
- crate `esplugin` a `libloadorder`, které linkuje kód pořadí načítání a které
  deklarují `GPL-3.0`.

Ostatní crate jazyka Rust v binárních souborech si ponechávají své vlastní licence
(MIT, Apache-2.0, BSD a podobné). Balík vydání nese jejich oznámení v
`licenses/crates/` spolu s přehledem každého crate a jeho licence.

Binární soubory také obsahují osm vlastních redistribuovatelných DLL DirectX od
Microsoftu (`d3dcompiler_47`, `d3dcompiler_43`, `d3dx9_43` a `d3dx11_43`, 32- a
64bitové), uložených komprimovaně gzipem (7,9 MB místo 17,9 MB). Eidos je rozbalí
do prefixu hry, když je potřebuje mód nebo nástroj. Zůstávají pod redistribučními
podmínkami Microsoftu; viz jejich
[původ](../../../crates/eidos-gamefeatures/assets/PROVENANCE.md).

Balík vydání také nese pod `runtimes/` instalátory Visual C++ 2015-2022 od
Microsoftu, instalátor .NET 8 Desktop Runtime a zip runtimu .NET 10, tak jak je
Microsoft publikuje. Jejich podmínky jsou v `licenses/microsoft-runtimes/`
(`vc_redist.txt`, `dotnet.txt`).

### Poděkování

- [ModOrganizer2](https://github.com/ModOrganizer2/modorganizer) a
  [usvfs](https://github.com/ModOrganizer2/usvfs): Eidos se řídí jejich chováním a
  jeho kompatibilita s MO2 byla ověřena proti jejich zdrojovému kódu
- [LOOT](https://loot.github.io/): řadicí engine, přes libloot
- [Fluorine-Manager](https://github.com/SulfurNitride/Fluorine-Manager),
  [Limo](https://github.com/limo-app/limo) a ostatní linuxoví správci:
  [project/landscape.md](../../../docs/project/landscape.md) s každým z nich Eidos
  porovnává
