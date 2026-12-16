<!-- eidos-i18n: source=README.md sha=38e5a9b2ca920843d915c64d86cd6b89d8719221 -->

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/brand/png/eidos-logo-1024.png">
  <img src="../../../assets/brand/png/eidos-logo-light-1024.png" alt="Eidos-Logo: ein E mit gebrochenen Balken neben einer hohlen Raute" width="280">
</picture>

# Eidos

Ein nativer Linux-Mod-Manager, der wie Mod Organizer 2
arbeitet und nie in Ihren Spielordner schreibt.

[![Latest release](https://img.shields.io/github/v/release/Project-Colony/Eidos?label=release&color=801f2c)](https://github.com/Project-Colony/Eidos/releases/latest)
[![CI](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-801f2c)](../../../LICENSE)
[![Platform: Linux](https://img.shields.io/badge/platform-linux-801f2c)](#installation)
[![Colony app: system](https://img.shields.io/badge/Colony-system-801f2c)](https://github.com/Project-Colony/Colony)

[Installation](#installation) | [Steam-Startoptionen](#steam-startoptionen) | [Unterstützte Spiele](#unterstützte-spiele) | [Dokumentation](docs/README.md) | [Übersetzungen](#übersetzungen) | [Datenschutz](#datenschutz) | [Releases](https://github.com/Project-Colony/Eidos/releases)

</div>

Unter Linux läuft Mod Organizer 2 in Wine. Limo schreibt Links in den
Spielordner, und Fluorine-Manager hängt eine Sicht auf Ihre Mods ein, die jedes
Programm im System sehen kann. Eidos ist ein natives Programm, das bei jedem
Start eine zusammengeführte Sicht auf Ihre Mods aufbaut: einen FUSE-Mount in
einem Mount-Namensraum, den nur die Prozesse des Spiels sehen. Nichts wird in
den Spielordner kopiert, also hinterlässt ein Absturz nichts aufzuräumen. Eidos
hat Spieldefinitionen für Skyrim, Fallout, Oblivion, Morrowind, Starfield und
Enderal sowie für Stellar Blade, Stardew Valley, 7 Days to Die und Crimson
Desert.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/screenshots/main-window.png">
  <img src="../../../assets/screenshots/main-window-light.png" alt="Das Hauptfenster von Eidos mit einer Instanz von Skyrim Special Edition. Links: die Mod-Liste in Prioritätsreihenfolge, gruppiert unter farbigen Separatoren namens Essentials, User Interface und Gameplay, mit der Zeile Overwrite ganz unten. Rechts: der Tab Plugins mit der Ladereihenfolge, dem Mod-Index jedes Plugins und einem Knopf Sort with LOOT." width="100%">
</picture>

> [!NOTE]
> Der Autor spielt Skyrim SE täglich über Eidos, mit SKSE,
> Script-Extender-Preloadern, Creation Club, mit LOOT sortierten
> Ladereihenfolgen und Spielständen pro Profil. Das ist bisher die einzige
> Spielfamilie, die im echten Spiel erprobt ist. Zehn weitere Bethesda-Spiele
> und vier andere sind verdrahtet und brauchen Tester (siehe
> [Unterstützte Spiele](#unterstützte-spiele)). Ergebnisse aus diesen Spielen
> gehören in den [Issue-Tracker](https://github.com/Project-Colony/Eidos/issues).

## Warum Eidos

- Die zusammengeführte Sicht liegt in einem privaten Mount-Namensraum, den nur
  der Prozessbaum des Spiels sehen kann. Andere Programme, auch ein zweites
  Spiel, sehen den echten Spielordner. Wenn das Spiel endet oder beendet wird
  oder der Rechner den Strom verliert, verschwindet der Namensraum mit seinen
  Prozessen.
- Jedes Profil hat seine eigenen `modlist.txt`, `plugins.txt`, `loadorder.txt`,
  INIs und Spielstände, über einem einzigen `mods/`-Ordner, den sich alle
  Profile teilen. Beim Start werden die Plugin-Dateien und das
  Spielstandverzeichnis des Profils per Bind-Mount über die eigenen Pfade des
  Spiels gelegt, sodass ein Profilwechsel Ladereihenfolge und Spielstände
  zusammen wechselt.
- Eidos installiert keinen setuid-Helfer und keinen Systemdienst und braucht
  weder `sudo setcap` noch eine Änderung an `/etc/fuse.conf`. Der FUSE-Daemon
  läuft für einen Start als Ihr Benutzer und endet mit dem Spiel.
- Vor jedem Lauf legt Eidos einen Schnappschuss der Ladereihenfolge an.
  Beschädigt ein Absturz `plugins.txt`, vergleicht der Tab Diagnostics sie mit
  dem Schnappschuss, und *Restore the pre-session order* stellt die alte
  Reihenfolge wieder her. Hinterlässt das Spiel eine `plugins.txt`, in der jedes
  Plugin ausgeschaltet ist, behält Eidos die Ladereihenfolge des Profils und
  zeigt den Grund an.
- *Test run* startet das Spiel mit den Mods des Profils, ohne Mods oder nur mit
  den ausgewählten eingeschalteten Mods und deren Mastern. Spielstände,
  INI-Änderungen, Plugin-Zustand, Overwrite-Ausgabe und Logs dieses Laufs gehen
  nach `<instance>/test-run/`, und wenn das Spiel endet, behalten oder verwerfen
  Sie jede Gruppe. Schreibzugriffe außerhalb davon, etwa auf die Wine-Registry,
  werden nicht umgeleitet ([Testläufe](docs/guide/usage.md#testläufe)).
- Eidos indiziert die schreibgeschützten Ebenen einmal beim Mount, sodass das
  Finden einer Datei ein einziger Hash-Zugriff ist statt einer Prüfung in jedem
  Mod-Ordner. Auf einer echten, normal gespielten Skyrim-SE-Instanz senkte das
  die Ladezeit eines Spielstands von etwa 20 Sekunden auf 6 bis 7 und die
  Verzeichnis-Scans einer Sitzung von 5,6 Millionen auf 335 Tausend
  ([internals/performance.md](../../../docs/internals/performance.md)).

### Wie es sich vergleicht

| | Eidos | MO2 über Wine | Fluorine-Manager | Limo / Link-Deployer |
|---|---|---|---|---|
| Manager läuft nativ | ja | nein, eine Windows-App in Wine | ja (Qt-Portierung) | ja |
| Spielverzeichnis unangetastet | ja, immer | ja | ja | nein, Links werden hineingeschrieben |
| Zusammengeführte Sicht sichtbar für | nur das Spiel | nur das Spiel | das ganze System | entfällt |
| Aufräumen nach Absturz nötig | keines | keines | Wiederherstellung toter Mounts | manuelles Zurücknehmen |
| Root-Mods (ENB, Preloader) | ja, nativ | Plugin nötig | Plugin nötig | teilweise |
| Benötigte Privilegien | keine | keine | `/etc/fuse.conf` ändern | keine |

[project/landscape.md](../../../docs/project/landscape.md) hat eine längere
Tabelle mit jedem Ansatz unter Linux.

## Arbeitet wie Mod Organizer 2

Das Hauptfenster hat den zweigeteilten Aufbau von MO2. Die Mod-Liste links steht
in Prioritätsreihenfolge: Eine Mod weiter unten in der Liste gewinnt ihre
Dateikonflikte gegen die Mods darüber. Die Zeile Overwrite ganz unten gewinnt
gegen alle. Sie enthält die Dateien, die das Spiel und Ihre Tools durch die
zusammengeführte Sicht schreiben. Der rechte Bereich hat den Tab Plugins mit der
Ladereihenfolge sowie die Tabs Data, Conflicts, Overwrite, Archives, Saves,
Downloads und Diagnostics. Profile, Separatoren, Kategorien und der Assistent
beim ersten Start funktionieren wie in MO2.

Eidos liest und schreibt die eigenen Dateien von MO2, sodass eine
MO2-Einrichtung mitkommt:

- Eine mit CLF3 oder Jackify installierte Wabbajack-Liste oder eine andere
  MO2-Instanz öffnet sich als portable Eidos-Instanz. Eidos liest ihren
  `mods/`-Ordner, jede `profiles/<name>/modlist.txt` und die Plugin-Listen und
  behält ihre `ModOrganizer.ini`.
- Eidos bearbeitet die `meta.ini` einer Mod an Ort und Stelle und lässt jeden
  Schlüssel, den es nicht ändert, Byte für Byte stehen, sodass Version,
  Nexus-ID, Kategorie und Bewertung aus MO2 unverändert zurückkommen.
- Eine versteckte Datei bekommt die Endung `.mohidden` von MO2, der
  Kategorienkatalog ist `categories.dat` und `nexuscatmap.dat` von MO2, und
  jeder Nexus-Download bekommt eine `.meta`-Datei im MO2-Format daneben.
- *Import from MO2* im Profilmenü übernimmt Mod-Reihenfolge und
  Ladereihenfolge eines MO2-Profils (`eidos import <game> <mo2-profile>` im
  Terminal). *Import from ModOrganizer.ini* im Dialog Executables fügt die Tools
  einer Wabbajack-Liste oder MO2-Instanz hinzu
  (`eidos tool <game> import-mo2 --write`). `eidos export` schreibt das
  CSV-Format von MO2.

## Ein Start, Schritt für Schritt

```mermaid
flowchart TB
    accTitle: Wie ein Start über Eidos abläuft
    accDescr: Der Store startet eidos-gui, das eidos play ausführt. eidos play legt einen privaten Mount-Namensraum an, der eine FUSE-Union aus dem Overwrite, den Mods und dem eigenen Data-Ordner des Spiels am Data-Pfad des Spiels enthält. Das Spiel liest die zusammengeführte Sicht, und seine Schreibzugriffe landen im Overwrite. Andere Programme sehen nur den echten Spielordner, der nie beschrieben wird.

    STORE["Steam, Heroic oder Legendary<br/>eidos-gui %command% oder Wrapper"]
    GUI["eidos-gui<br/>das Fenster, mountet nichts"]
    CLI["eidos play<br/>mountet, startet das Spiel, hängt aus"]

    subgraph NS["Privater Mount-Namensraum, einer pro Start"]
        subgraph STACK["Data-Union, oberste Ebene zuerst"]
            OW["Overwrite<br/>die beschreibbare Ebene"]
            MODS["Eingeschaltete Mods<br/>nach Priorität, die oberste gewinnt"]
            BASE["Data des Spiels<br/>unterste Ebene"]
        end
        VIEW["Zusammengeführte Sicht<br/>FUSE, am eigenen Data-Pfad des Spiels"]
        GAME["Proton und das Spiel"]
    end

    DISK[("Spielordner auf der Platte<br/>nie beschrieben")]
    OTHER["Andere Programme<br/>Dateimanager, Backups, ein zweites Spiel"]

    STORE --> GUI
    GUI -->|Run| CLI
    CLI -->|legt an| NS
    OW ~~~ MODS ~~~ BASE
    STACK --> VIEW
    VIEW -->|geliefert an| GAME
    GAME -.->|neue und geänderte Dateien| OW
    DISK -.->|Bind-Mount| BASE
    OTHER -->|sehen nur| DISK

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

Weinrote Kästen sind Teile von Eidos. Das Overwrite mit dem kupferfarbenen Rand
ist die einzige beschreibbare Ebene.

1. Der Store startet `eidos-gui` mit dem Befehl des Spiels: Steam über die
   Startoption des Spiels, Heroic oder Legendary über Eidos als Wrapper des
   Spiels. Noch ist nichts gemountet.
2. *Run* startet `eidos play`, das einen privaten Mount-Namensraum anlegt.
3. Darin hängt `eidos play` den echten Data-Ordner des Spiels per Bind-Mount
   als unterste Ebene in die Instanz ein und mountet die zusammengeführte Sicht
   am eigenen Data-Pfad des Spiels: die eingeschalteten Mods über dem
   Data-Ordner in Prioritätsreihenfolge und das Overwrite obenauf als einzige
   beschreibbare Ebene.
4. Die Spielstände und Plugin-Dateien des Profils werden per Bind-Mount über
   die Pfade des Spiels gelegt. Eine zweite Union deckt das Spielverzeichnis
   selbst ab, wenn Root-Mods sie brauchen.
5. Proton und das Spiel starten im Namensraum, mit dem Befehl, den der Store
   übergeben hat. Eidos startet das Spiel nie selbst mit Proton. Wenn das Spiel
   endet, verschwinden der Namensraum und seine Mounts mit ihm.

[internals/architecture.md](../../../docs/internals/architecture.md) erklärt
den Entwurf und warum er FUSE verwendet.

## Was es tut

<table>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/conflicts-pane.png" width="100%" alt="Tab Conflicts: die sieben Mods im Konflikt, jeweils mit der Zahl ihrer umstrittenen Dateien, die sie gewinnen, darunter die acht umstrittenen Texturdateien der ausgewählten Mod Skyrim 202X, jede als gewonnen oder an Cathedral Landscapes oder Majestic Mountains verloren markiert, und ein Konflikt eines Archiv-Eintrags mit seinem Gewinner"><br><sub>Conflicts: jede umstrittene Datei und die Mod, die sie gewinnt</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/executables-dialog.png" width="100%" alt="Der Dialog Executables mit ausgewähltem DynDOLOD: sein Pfad, seine Voraussetzungen mit drei mit Eidos gelieferten DLLs und nicht gefundenem .NET 10, Capture output into auf dem Overwrite belassen, und die Knöpfe Pin to top, Hide from picker und Desktop shortcut"><br><sub>Executables: die Voraussetzungen eines Tools und wohin seine Ausgabe geht</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/data-pane.png" width="100%" alt="Tab Data: der zusammengeführte Data-Ordner als Baum, mit der Mod oder dem Overwrite, aus dem jeder Ordner und jede Datei stammt, und den Knöpfen Reveal, View und Hide in jeder Zeile"><br><sub>Data: die zusammengeführte Sicht als Baum und die Mod, aus der jede Datei stammt</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/diagnostics-pane.png" width="100%" alt="Tab Diagnostics ohne gefundene Probleme: Karten für die Spieldateien mit einem Knopf Freeze this version, die Fenstergröße, FUSE-Passthrough, neun Plugins, deren Record-Grenzen nicht geprüft werden konnten, Master, im Overwrite liegengebliebene generierte Dateien, die Proton-Version mit einem Knopf Rebuild prefix, ein Archiv, das kein Plugin lädt, und die acht Script-Extender-Plugins, die geladen wurden"><br><sub>Diagnostics: was vor und nach einem Lauf geprüft wird</sub></td>
  </tr>
  <tr>
    <td colspan="2" valign="top"><img src="../../../assets/screenshots/fomod-installer-top.jpg" width="100%" alt="Ein FOMOD-Installer bei Schritt 1 von 2: eine Wahl zwischen 1K-, 2K- und 4K-Texturen, zwei optionale Extras, ein Vorschaubild der gewählten Option und ihre Beschreibung"><br><sub>Ein FOMOD-Installer mit Bild und Beschreibung der Option</sub></td>
  </tr>
</table>

### Mods und Plugins

- Eidos installiert einfache Archive, FOMOD-Assistenten, BAIN-Pakete von Wrye
  Bash, OMOD-Container mit unterstützten OBMM-Skripten und alles andere über
  eine manuelle Auswahl. Eine FOMOD-Mod neu zu installieren oder zu
  aktualisieren öffnet den Assistenten mit den Antworten der letzten
  Installation.
- Root-Mods (Script-Extender-Preloader, ENB, Engine Fixes) funktionieren ohne
  Root-Builder-Plugin.
- Die Ladereihenfolge hat eine eingebaute LOOT-Sortierung, Mod-Indizes so, wie
  das Spiel sie berechnet, Warnungen vor fehlenden Mastern, und Ihre DLC- und
  Creation-Club-Inhalte erscheinen als nicht verwaltete Zeilen. Plugins, die
  LOOT als dreckig markiert, bereinigt xEdits QuickAutoClean in eine Mod namens
  `Cleaned plugins`, nie an Ort und Stelle.
- Mit Strg+Z und Strg+Umschalt+Z machen Sie Änderungen an der Mod-Liste und der
  Ladereihenfolge rückgängig und stellen sie wieder her. Bei Spielständen von
  Skyrim und Fallout 4 fragt Eidos vorher nach und nennt die Plugins, wenn Sie
  eine Mod deaktivieren oder entfernen, die einer der drei neuesten Spielstände
  des Profils verwendet.

Spalten, Filter und Mausgesten der Mod-Liste stehen in
[usage.md](docs/guide/usage.md#die-mod-liste), und jeder Tab des Fensters unter
[Die Tabs](docs/guide/usage.md#die-tabs).

### Instanzen und Profile

- Eine Instanz ist global, unter `~/.local/share/Colony/Eidos/instances/`
  verwaltet, oder portabel: ein eigenständiger Ordner, den Sie überall ablegen
  und verschieben können, wie bei den portablen Instanzen von MO2. Das Fenster,
  der Steam-Start und jeder CLI-Befehl nehmen die zuletzt verwendete, und jeder
  Befehl nimmt den Ordner einer Instanz anstelle einer Spiel-ID
  ([usage.md](docs/guide/usage.md#instanzen-global-und-portabel)).
- Spielstände gehören zum Profil. Bei Spielständen von Skyrim und Fallout 4
  vergleicht Eidos jeden Spielstand mit Ihren aktuellen Plugins und bietet einen
  Knopf an, der aktiviert, was er braucht. Nach jeder Sitzung werden die
  neuesten Spielstände für Steam Cloud ins Präfix zurückkopiert.
- Eine Instanz kann das Spiel aus einer Kopie seines Ordners starten: der
  eigenen Kopie einer Wabbajack-Liste oder der, die *Freeze this version*
  anlegt, sodass ein Store-Update die Dateien, mit denen das Spiel läuft, nicht
  ändert
  ([usage.md](docs/guide/usage.md#spieldateien-die-store-installation-oder-eine-kopie)).
- Ein Profil kann Startvariablen und Wrapper für die Läufe seines Spiels und
  seiner Tools tragen, und *Backups* hält Wiederherstellungspunkte seiner
  Mod-Liste, seiner Ladereihenfolge und seiner INIs. `eidos sessions` listet
  die aufgezeichneten Läufe und vergleicht einen mit dem aktuellen Zustand.
- Eidos 1.18.4 und älter legte seine Dateien in `~/.config/eidos/`,
  `~/.local/share/eidos/` und `~/.local/state/` ab. Der erste Start einer
  neueren Version überträgt sie in die Colony-Ordner, die unter
  [Datenschutz](#datenschutz) aufgeführt sind
  ([internals/paths.md](../../../docs/internals/paths.md#moving-off-the-old-layout)).

### Nexus

- Wenn Sie sich in Ihrem Browser bei Nexus anmelden, kann Eidos die „Mod
  Manager Download“-Links der Website übernehmen, Updates prüfen und Autoren
  anzeigen. `eidos nxm --register`, das `install.sh` für Sie ausführt, macht
  Eidos zum `nxm://`-Handler.
- Ein Update folgt der Nachfolgerkette, die der Autor auf Nexus gesetzt hat, und
  ersetzt den Ordner der Mod durch die neue Datei, wobei ein Backup der alten
  angeboten wird. Die Mod behält Priorität und Aktivierungszustand, und die bei
  der Installation gespeicherten FOMOD-Antworten werden erneut abgespielt.
- Collections werden anhand ihrer Rezepte installiert, mit fortsetzbarem
  Fortschritt und einem Bericht über die Schritte, die Eidos nicht unterstützt.
  Bei einem kostenlosen Konto öffnet Eidos nacheinander die Nexus-Seite jeder
  fehlenden benötigten Datei, und Sie drücken den Download-Knopf der Seite
  ([usage.md](docs/guide/usage.md#eine-nexus-collection-installieren)).
- *Offline mode* (Preferences, Nexus) unterbindet den Nexus-Zugriff und die
  tägliche Release-Prüfung.

### Werkzeuge

- xEdit, BodySlide, DynDOLOD und andere Modding-Werkzeuge laufen durch die
  zusammengeführte Sicht im Wine-Präfix des Spiels (Steams Proton-Präfix oder
  das, das Heroic eingerichtet hat). Was sie schreiben, landet im Overwrite, und
  *Create mod...* verschiebt es in eine neue Mod.
- Für Skyrim SE findet Eidos SSEEdit, SSEEdit QuickAutoClean, PGPatcher,
  Pandora, Nemesis, FNIS, BodySlide, DynDOLOD, TexGen, xLODGen, Synthesis und
  BethINI Pie im Spielordner, in einer Mod oder in dem Werkzeugordner, den Sie
  neben Ihren Spielen halten, jeweils mit den Runtimes, die es braucht. Die
  anderen Spiele haben ihre eigene Liste.
- Es wird nichts heruntergeladen, bevor Sie die Voraussetzungen eines Tools
  installieren. Das Release-Bundle enthält die Installer für Microsofts Visual
  C++ 2015-2022 und die .NET 8 Desktop Runtime sowie die .NET-10-Runtime. Ohne
  das Bundle lädt Eidos dieselben Dateien von Microsoft herunter und prüft jede
  gegen die in Eidos eingebaute SHA-256.

[guide/tools.md](docs/guide/tools.md) behandelt Einrichtung, Runtimes und
Ausgabe jedes Tools.

### Diagnose

Der Tab Diagnostics listet fehlende Master, Archive, die kein Plugin lädt,
Abweichungen in der Mod-Liste und eine beschädigte Ladereihenfolge und nach
einem Lauf die Plugins, die das Log des Script Extenders als geladen ausweist.
Weitere Karten prüfen den Script Extender gegen die Spielversion, die
Steam-Startoption, die Proton-Version, `PROTON_ENABLE_NVAPI` für DLSS,
`enblocal.ini`, `vm.max_map_count` und das Absturzlog der letzten Sitzung;
[troubleshooting.md](docs/guide/troubleshooting.md#health-karten) listet jede
Karte auf.

*Find the mod behind a problem* wiederholt Testläufe mit jeweils der Hälfte der
Verdächtigen, sodass 200 Verdächtige etwa 8 Läufe brauchen
([usage.md](docs/guide/usage.md#die-mod-hinter-einem-problem-finden)).
`eidos check <instance> [--json]` führt die Prüfungen aus, die kein Fenster
brauchen, und endet mit 1, wenn es ein Problem findet. *Copy report* kopiert
einen Bericht, in dem Ihr Home-Ordner als `~` und Ihr Benutzername als `<user>`
geschrieben sind, und *Save tree* im Tab Data schreibt den zusammengeführten
Data-Baum mit der Quelle jeder Datei, auf dieselbe Weise geschwärzt.

## Unterstützte Spiele

| Spiel | Stand | Hinweise |
|---|---|---|
| Skyrim Special Edition und Anniversary Edition | täglich gespielt | SKSE, Preloader, Creation Club, LOOT |
| Fallout 4 | durchgängig verdrahtet, braucht Tester | F4SE wird automatisch eingesetzt, Archivinvalidierung, Ladereihenfolge mit Sternchen, LOOT, `.fos`-Spielstände ([guide/fallout4.md](docs/guide/fallout4.md)) |
| Skyrim LE, Skyrim VR, Enderal SE, Fallout 4 VR, Starfield | verdrahtet, braucht Tester | |
| Fallout 3, Fallout NV, Oblivion, Morrowind | verdrahtet, braucht Tester | das Spiel ordnet Plugins nach Dateidatum; Eidos setzt die Daten nur im Mount, eine Reihenfolge pro Profil |
| Stellar Blade | verdrahtet, braucht Tester | Unreal-`.pak`-Mods in `~mods` |
| Stardew Valley | verdrahtet, braucht Tester | SMAPI-Mods, SMAPI getrennt installiert; nur die Windows-Version unter Proton |
| 7 Days to Die | verdrahtet, braucht Tester | `Mods/`-Ordner neben dem Spiel |
| Crimson Desert | verdrahtet, braucht Tester | nur Code-Mods (ASI, ReShade, Lader-DLLs in `bin64`); PAZ-Daten-Mods nicht unterstützt |

Ein Spiel ist eine TOML-Datei, und Ihre eigene kann ohne Neubau in
`~/.config/Colony/Eidos/games/` liegen
([internals/adding-games.md](../../../docs/internals/adding-games.md)).

## Installation

Sie brauchen:

- x86_64-Linux. Die Release-Binärdateien brauchen glibc 2.39 oder neuer.
- FUSE 3: `fusermount3` in Ihrem `PATH` und ein `/dev/fuse`, das Ihr Benutzer
  öffnen kann.
- Eine 7-Zip-Binärdatei (`7z`, `7zz` oder `7za`) für Mod-Archive.
- Ein Proton-Spiel, das sein Store einmal gestartet hat, damit sein Wine-Präfix
  existiert. Eidos erkennt die Steam-Kopie jedes Spiels unter
  [Unterstützte Spiele](#unterstützte-spiele). Es erkennt auch die GOG- und
  Epic-Kopien von Skyrim SE, die Epic-Kopien von Fallout 3 und Fallout: New
  Vegas und die GOG-Kopie von Stardew Valley, die über Heroic oder Legendary
  laufen.
- Unprivilegierte User-Namensräume. Wenn eine Kernel-Einstellung sie blockiert
  (`kernel.unprivileged_userns_clone=0`, `user.max_user_namespaces=0` oder
  AppArmors `kernel.apparmor_restrict_unprivileged_userns=1`), nennt die
  Fehlermeldung beim Start sie und gibt den `sudo sysctl`-Befehl an, der sie
  ändert.

Dann:

1. Installieren Sie Eidos aus Colony, oder laden Sie
   `eidos-linux-bundle.tar.gz` aus dem
   [neuesten Release](https://github.com/Project-Colony/Eidos/releases/latest)
   herunter, entpacken Sie es und führen Sie `./install.sh` aus (siehe
   [Direkter Download der Binärdateien](#direkter-download-der-binärdateien)).
2. Klicken Sie in Steam mit der rechten Maustaste auf das Spiel, öffnen Sie die
   Eigenschaften und setzen Sie die Startoptionen auf den absoluten Pfad von
   Eidos, gefolgt von `%command%`, wie in der Tabelle unten.
3. Drücken Sie Spielen. Eidos öffnet sich auf der Instanz dieses Spiels.
   Installieren Sie Mods, sortieren Sie mit LOOT und drücken Sie dann *Run*, um
   das Spiel durch die zusammengeführte Sicht zu starten.

| Einrichtung | Startoption oder Wrapper | Anleitung |
|---|---|---|
| Colony | `~/.local/share/Colony/apps/Eidos/eidos-linux %command%` | [Über Colony](docs/guide/install.md#über-colony) |
| Release-Bundle | `~/.local/bin/eidos-gui %command%`, oder `/usr/local/bin/eidos-gui %command%` nach `./install.sh --system` | [Ein Release-Bundle](docs/guide/install.md#ein-release-bundle) |
| Arch-Paket | `/usr/bin/eidos-gui %command%` | [Arch](docs/guide/install.md#arch) |
| Build aus dem Quelltext mit `just install` | `~/.local/bin/eidos-gui %command%` | [Aus dem Quelltext](docs/guide/install.md#aus-dem-quelltext) |
| Heroic, für die GOG- und Epic-Kopien oben | In den Einstellungen des Spiels in Heroic ein Wrapper mit dem absoluten Pfad von `eidos-gui` (oder `eidos-linux`) als ausführbarer Datei und ohne Argumente | [Das Spiel starten](docs/guide/usage.md#das-spiel-starten) |
| Legendary allein | `wrapper =` und der absolute Pfad von `eidos-gui` (oder `eidos-linux`) im Abschnitt `[<app>]` des Spiels in `~/.config/legendary/config.ini` oder unter `[default]` | [Das Spiel starten](docs/guide/usage.md#das-spiel-starten) |

### Über Colony (empfohlen)

Suchen Sie in [Colony](https://github.com/Project-Colony/Colony) nach Eidos und
installieren Sie es. Updates kommen über den Launcher. Colony installiert eine
einzige Datei, `eidos-linux`: das Fenster und zugleich die Kommandozeile
`eidos`, wenn sie über einen Link namens `eidos` aufgerufen wird. Diese Datei
enthält weder das Hilfsprogramm für die NIF-Modellvorschau noch die
Microsoft-Runtimes des Release-Bundles. Ohne das Hilfsprogramm zeigt der
Vorschaubereich einen Hinweis, alles andere funktioniert, und Eidos lädt eine
Runtime von Microsoft herunter, wenn Sie die Voraussetzungen eines Tools
installieren. [install.md](docs/guide/install.md#über-colony) erklärt den
`eidos`-Link und den Nexus-Download-Handler.

### Arch Linux

Eidos ist nicht im AUR. Aus einem Klon dieses Repositorys baut das PKGBUILD den
aktuellen Stand von `main` als Paket `eidos-git`:

```bash
cd packaging && makepkg -si
```

Es installiert `eidos`, `eidos-gui`, `eidos-nif-preview`, `eidos-fuse` und
`eidos-launch` nach `/usr/bin`, mit einem systemweiten `nxm://`-Handler, einem
Desktop-Eintrag und den Icons, und hängt von `fuse3`, `7zip` und `xdg-utils`
ab. Es liefert keinen `runtimes/`-Ordner mit, also werden die
Microsoft-Runtimes heruntergeladen, wenn ein Tool sie braucht. Zum
Aktualisieren führen Sie `makepkg -si` erneut aus.

### Direkter Download der Binärdateien

Laden Sie ein Asset aus dem
[neuesten Release](https://github.com/Project-Colony/Eidos/releases/latest)
herunter:

| Asset | Was es ist |
|---|---|
| `eidos-linux` | das ganze Programm in einer Datei, so wie Colony es installiert |
| `eidos-linux-bundle.tar.gz` | `eidos`, `eidos-gui`, das NIF-Vorschau-Hilfsprogramm, die Installer für Visual C++ 2015-2022 und die .NET 8 Desktop Runtime sowie die .NET-10-Runtime, Icons, Lizenzhinweise und ein Installer, der den Desktop-Eintrag und den Nexus-Download-Handler registriert |

Prüfen Sie den Download zuerst, wie die
[Richtlinie zur Codesignierung](#richtlinie-zur-codesignierung) zeigt, dann:

```bash
tar xzf eidos-linux-bundle.tar.gz
cd eidos-linux-bundle
./install.sh
```

Der Installer legt die Binärdateien ohne sudo nach `~/.local/bin` und kopiert
das `runtimes/` des Bundles nach `~/.local/share/Colony/Eidos/runtimes`. Seine
Optionen (`--system`, `--bindir DIR`, `--from DIR` und `--cap` für das
experimentelle FUSE-Passthrough) stehen in
[install.md](docs/guide/install.md#ein-release-bundle).

Eidos aktualisiert sich nicht selbst. Zum Aktualisieren führen Sie das
`install.sh` des neuen Bundles aus ([Aktualisieren](docs/guide/install.md#aktualisieren)
nennt die anderen Wege). Wenn ein neueres Release erschienen ist, erscheint nach
Help in der Menüleiste ein Link zu dessen Release Notes; die Zeile
Release-Prüfung unter [Datenschutz](#datenschutz) sagt, wann Eidos nachsieht.

### Aus dem Quelltext bauen

```bash
git clone https://github.com/Project-Colony/Eidos && cd Eidos
just build
just install
```

Benötigt Rust 1.100 oder neuer, dazu `just`, CMake 3.20+ und einen
C++17-Compiler für das NIF-Vorschau-Hilfsprogramm. `just build` nutzt das
Release-Profil mit einer Codegen-Einheit und Fat LTO, und
`just profile=dev build` kompiliert schneller.
[install.md](docs/guide/install.md#aus-dem-quelltext) nennt die Bauzeiten, die
Größen der Binärdateien und die Befehle ohne `just`.

### Steam-Startoptionen

Eidos läuft als Startbefehl des Spiels, und so mountet es, bevor das Spiel
startet. Die meisten Konfigurationen brauchen nur diese Zeile:

```
~/.local/bin/eidos-gui %command%
```

> [!IMPORTANT]
> Steam liest Ihren `PATH` nicht. Schreiben Sie den absoluten Pfad Ihrer
> Installation, so wie ihn die Tabelle unter [Installation](#installation)
> angibt. Aus Colony lautet er `~/.local/share/Colony/apps/Eidos/eidos-linux`.

Wenn Sie Eidos selbst öffnen, statt Spielen zu drücken, übergibt *Run* das
Spiel an seinen Store: Es führt `steam -applaunch <appid>` aus, öffnet einen
`heroic://launch`-Link oder führt `legendary launch <app>` aus. Der Store wendet
dann die Startoption oder den Wrapper an und startet Eidos erneut, und Sie
drücken *Run* in diesem Fenster. Fehlt die Einstellung des Stores, startet
*Run* nichts und zeigt, welche Einstellung hinzuzufügen ist. Mit *Start the
game at once when a store opens Eidos* (Preferences, standardmäßig aus) führt
Eidos die Prüfungen aus Diagnostics aus und startet das Spiel, ohne sein
Fenster zu zeigen, wenn nichts Aufmerksamkeit braucht.

Umgebungsvariablen kommen vor diese Zeile. Sie können sie kombinieren.

| Für | Vor die Zeile setzen |
|---|---|
| DLSS mit Community Shaders | `PROTON_ENABLE_NVAPI=1`. Ohne sie startet DLSS nicht, und es erscheint kein Fehler; die vollständige Checkliste steht in [guide/graphics.md](docs/guide/graphics.md) |
| einen FPS-Zähler auf dem Bildschirm | `DXVK_HUD=fps` |
| Frame-Interpolation auf Treiberebene ohne Mod (RTX 40/50) | `NVPRESENT_ENABLE_SMOOTH_MOTION=1`, niemals zusammen mit der eigenen Frame Generation von Community Shaders |
| ausführliche Logs für einen Fehlerbericht | `EIDOS_LOG=debug` (Sitzungs-Logs landen in `~/.local/share/Colony/Eidos/logs/`) |
| diesen Start an eine portable Instanz gebunden | `EIDOS_INSTANCE=/path/to/folder`. Ohne sie öffnet Eidos die zuletzt verwendete Instanz |
| das Fenster für einen Start, solange *Start the game at once* an ist | `EIDOS_WINDOW=1` |

Für Community Shaders mit DLSS und Frame Generation lautet die Zeile:

```
PROTON_ENABLE_NVAPI=1 ~/.local/bin/eidos-gui %command%
```

Dieselben Variablen können stattdessen in den Startvariablen eines Profils
stehen, was sie pro Profil hält und auch auf Tool-Läufe anwendet
([usage.md](docs/guide/usage.md#variablen-und-wrapper-pro-profil)). Die
Debug-Schalter des Mounts (`EIDOS_FUSE_STATS`, `EIDOS_FUSE_THREADS`,
`EIDOS_FUSE_TRACE` und die Bisektionsschalter für Cache und Index) stehen in
[troubleshooting.md](docs/guide/troubleshooting.md#das-vfs-diagnostizieren),
und
[Warum Passthrough standardmäßig aus ist](docs/guide/troubleshooting.md#warum-passthrough-standardmäßig-aus-ist)
behandelt `EIDOS_FUSE_PASSTHROUGH`.

## Dokumentation

Alles steht in [docs/](../../../docs/), geordnet danach, wer liest, unter
[docs/README.md](docs/README.md). Die Seiten, die die meisten brauchen:

| Dokument | Was es behandelt |
|---|---|
| [guide/install.md](docs/guide/install.md) | Eidos auf Ihren Rechner bringen und Steam darauf zeigen lassen |
| [guide/usage.md](docs/guide/usage.md) | die CLI und die GUI, von Anfang bis Ende |
| [guide/tools.md](docs/guide/tools.md) | xEdit, BodySlide, DynDOLOD: sie hinzufügen, und die Runtimes, die ihr Name auswählt |
| [guide/fallout4.md](docs/guide/fallout4.md) | Fallout 4: warum es keinen Start-Hack braucht, die Versionszweige, der Absturz durch Waffentrümmer auf NVIDIA |
| [guide/graphics.md](docs/guide/graphics.md) | Community Shaders, DLSS und Frame Generation: die Startoption und die Einstellungen, die sie ohne Fehlermeldung stoppen |
| [guide/troubleshooting.md](docs/guide/troubleshooting.md) | wenn etwas falsch aussieht: Schalter, Zähler, bekannte Probleme |

[SECURITY.md](../../../SECURITY.md) enthält die Sicherheitsrichtlinie und
beschreibt, wie Sie eine Schwachstelle melden.

## Übersetzungen

Die Seiten, die ein Spieler braucht, sind in 15 Sprachen übersetzt. Englisch ist
maßgeblich: Wenn eine Übersetzung ihm widerspricht, hat die englische Datei
recht.

[Français](../fr/README.md) | [Русский](../ru/README.md) | [Deutsch](README.md) | [Español](../es/README.md) | [Português (BR)](../pt-BR/README.md) | [简体中文](../zh-CN/README.md) | [Polski](../pl/README.md) | [Italiano](../it/README.md) | [Українська](../uk/README.md) | [日本語](../ja/README.md) | [繁體中文](../zh-TW/README.md) | [Čeština](../cs/README.md) | [한국어](../ko/README.md) | [Türkçe](../tr/README.md) | [Nederlands](../nl/README.md)

Alles andere ist auf Englisch: `docs/internals/`, `docs/project/`,
`CHANGELOG.md` und `SECURITY.md`. Jede Übersetzung trägt den Hash der
englischen Datei, aus der sie gemacht wurde, und die CI schlägt fehl, bis eine
veraltete Übersetzung aktualisiert und neu gestempelt ist
([internals/contributing.md](../../../docs/internals/contributing.md#build-and-test)).

## Richtlinie zur Codesignierung

Jedes Release-Asset wird von der Organisation Project Colony in der CI signiert,
niemals auf dem Rechner eines Entwicklers. Neben jedem Asset auf der
Release-Seite:

| Datei | Was sie ist |
|---|---|
| `<asset>.sig` | eine ed25519-Signatur über das Asset, erstellt mit dem Release-Schlüssel der Organisation |
| `<asset>.meta` | drei Zeilen, die das Asset an seinen Dateinamen, seinen sha256 und die Release-Version binden |
| `<asset>.meta.sig` | eine ed25519-Signatur über die `.meta` |

Der private Schlüssel ist ein Geheimnis der Organisation und wird nur vom
gemeinsamen
[Sign-and-publish-Workflow](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/.github/workflows/sign-and-publish.yml)
verwendet, in einem Job, der nichts baut; die Jobs, die Eidos kompilieren,
bekommen ihn nie zu sehen. Colony prüft alle drei Dateien, bevor es Eidos
installiert oder aktualisiert, und verweigert ein Release, das älter ist als das
installierte. So prüfen Sie einen Download selbst mit OpenSSL 3 (dieselben
Befehle funktionieren für jedes Asset):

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

Wie Releases gebaut, signiert und veröffentlicht werden:
[design/releases.md](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/design/releases.md#5-signing).

## Datenschutz

Eidos sendet keine Telemetrie, keine Analysedaten und keine Absturzberichte. Es
verbindet sich nur mit den Servern in dieser Tabelle und nur für die dort
genannte Aktion. Der Offline-Modus (Preferences, Nexus) unterbindet jede
Verbindung zu Nexus und die tägliche Release-Prüfung.

| Daten | Gespeichert oder gesendet | Wo, und warum |
|---|---|---|
| Preferences, Instanzliste, Spieldefinitionen und Erweiterungsmanifeste | gespeichert | `~/.config/Colony/Eidos/` |
| Instanzen, Tool-Runtimes, Sitzungs-Logs | gespeichert | `~/.local/share/Colony/Eidos/` oder der Ordner, den Sie für eine portable Instanz gewählt haben |
| LOOT-Masterlisten | gespeichert | `~/.cache/Colony/Eidos/loot/` |
| Release-Prüfung | gesendet | Beim Start, höchstens einmal am Tag, eine Anfrage an `api.github.com/repos/Project-Colony/Eidos/releases/latest`. Eidos liest nur das Release-Tag und lädt nichts herunter. Sie ist standardmäßig an und in Preferences abschaltbar, und sie entfällt im Offline-Modus und bei einer Kopie, die unter `/usr` außerhalb von `/usr/local` installiert ist und die ein Paketmanager aktualisiert. [Datenschutzerklärung von GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Nexus-Anmeldung | gesendet | Die Anmeldung öffnet `users.nexusmods.com` in Ihrem Browser, der das Ergebnis an einen Listener zurückgibt, den Eidos nur für diese Anmeldung auf `127.0.0.1` öffnet. Eidos tauscht es dann unter `users.nexusmods.com/oauth/token` gegen Tokens ein und holt die öffentlichen Schlüssel, mit denen Nexus sie signiert. [Datenschutzrichtlinie von Nexus Mods](https://help.nexusmods.com/article/20-privacy-policy) |
| Nexus-Zugangsdaten | gespeichert | Das Access- und das Refresh-Token, in `~/.config/Colony/Eidos/nexus.ini` mit Modus 0600. Eine `api_key=`-Zeile, die ein älteres Eidos dort geschrieben hat, bleibt erhalten, wird aber nie gelesen. Sie können sie löschen. |
| Nexus-Anfragen | gesendet | `api.nexusmods.com`, wenn Sie eine Nexus-Funktion verwenden: Ihr Kontoname und Premium-Status, Mod- und Dateidetails, Update-Prüfungen, Collections und Download-Links. Ihre Bewertungen und verfolgten Mods werden bei jeder Update-Prüfung gelesen und geschrieben, wenn Sie Endorse oder Track drücken. Mod-Anforderungen, Beschreibungen und Changelogs sowie die Collection-Suche gehen an `api.nexusmods.com/v2/graphql`. Jede Anfrage trägt Ihr Access-Token und nennt Eidos und seine Version. |
| Nexus-Downloads | gesendet | Die Dateien, die Sie anfordern, vom Nexus-CDN-Host, den der Download-Link nennt, gespeichert im Downloads-Ordner der Instanz mit einer `.meta` im MO2-Format neben jeder Datei. |
| `nxm://`-Links | gespeichert | `eidos nxm --register`, das `install.sh` für Sie ausführt, schreibt `~/.local/share/applications/eidos-nxm.desktop` und macht es über `xdg-mime` zum `nxm://`-Handler, sodass der „Mod Manager Download“-Knopf der Website seinen Link an Eidos übergibt. Das Arch-Paket installiert denselben Eintrag systemweit. |
| LOOT-Masterlisten | gesendet | `raw.githubusercontent.com/loot/...`, bei der ersten LOOT-Sortierung eines Spiels und immer dann, wenn Sie ein Update anfordern. Nichts von Ihnen wird gesendet. [Datenschutzerklärung von GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Tool-Runtimes | gesendet | Nur wenn Sie die Voraussetzungen eines Tools installieren, und nur für das, was das Release-Bundle nicht mitgeliefert hat (die einzelne Datei `eidos-linux` und ein Build aus den Quellen liefern nichts mit): die .NET-10-Runtime von `builds.dotnet.microsoft.com` und die Installer für Visual C++ und .NET 8 von `download.visualstudio.microsoft.com`, jeweils abgelehnt, wenn sie nicht zu der in Eidos eingebauten SHA-256 passen; das .NET-10-SDK, immer von `builds.dotnet.microsoft.com` und auf dieselbe Weise geprüft; und `winetricks` für die übrigen Voraussetzungen (.NET Framework 4.8, XACT, .NET 6 und 7), das herunterlädt, was es installiert, von Microsoft und den anderen Hosts, die winetricks verwendet. [Datenschutzerklärung von Microsoft](https://www.microsoft.com/en-us/privacy/privacystatement) |
| Sitzungs-Logs | gespeichert | `~/.local/share/Colony/Eidos/logs/`, Modus 0600: zehn Sitzungen pro Instanz, nach 30 Tagen bereinigt. Ihr Home-Ordner wird als `~` geschrieben und Ihr Benutzername als `<user>`, sodass ein Log unverändert in ein Issue eingefügt werden kann. Sie verlassen Ihren Rechner nie, es sei denn, Sie schicken sie ab. |
| Laufprotokolle | gespeichert | `<instance>/logs/sessions/`: für jeden Spiel- oder Tool-Lauf das Profil, die aktivierten Mods mit ihren Versionen und Nexus-Datei-IDs, die Plugin-Reihenfolge, eine Prüfsumme jeder Profil-INI, die Spiel- und Eidos-Versionen, der Exit-Code und die Spielstände, die der Lauf angelegt hat. Die 50 neuesten bleiben erhalten, `eidos sessions` liest sie, und `eidos pack` lässt sie weg. Sie bleiben auf Ihrem Rechner. |
| Update-Berichte | gespeichert | `<instance>/logs/updates/<mod>.json`: was das letzte Update oder Replace im Ordner dieser Mod geändert hat. `eidos pack` lässt sie weg. |
| Verknüpfungen | gespeichert | `install.sh` schreibt `eidos.desktop` und seine Icons unter `~/.local/share`; eine Tool- oder Profil-Verknüpfung, die Sie anlegen, kommt nach `~/.local/share/applications`. |
| Desktop-Benachrichtigungen | weder noch | Standardmäßig aus. Wenn an, gehen sie über D-Bus (`org.freedesktop.Notifications`) an den Benachrichtigungsdienst Ihres Desktops und nennen den Job, der geendet hat. |
| Links, die Sie öffnen | weder noch | Mod-Seiten und andere Links öffnen sich über `xdg-open` in Ihrem eigenen Browser. |
| Erweiterungen | weder noch | [Erweiterungen](docs/guide/extensions.md), die Sie installieren, laufen als eigene Programme auf Ihrem Rechner. Diese Tabelle deckt nicht ab, was sie tun. |

## Lizenz

Der ursprüngliche Code von Eidos steht unter GPL-3.0-or-later; siehe
[LICENSE](../../../LICENSE). Diese Teile stehen unter GPL-3.0 ohne die Option
„or later“:

- die OMOD-Skriptübersetzungen in `eidos-install`; siehe die
  [Danksagungen an die ursprünglichen Autoren](../../../crates/eidos-install/src/install/omod/known_handlers/UPSTREAM.md);
- das Hilfsprogramm `eidos-nif-preview`, gebaut auf der mitgelieferten
  nifly-Bibliothek; siehe seine
  [Komponentenlizenzen und Danksagungen](../../../crates/eidos-nif-preview/UPSTREAM.md);
- die Crates `esplugin` und `libloadorder`, die der Code für die
  Ladereihenfolge linkt und die `GPL-3.0` deklarieren.

Die anderen Rust-Crates in den Binärdateien behalten ihre eigenen Lizenzen (MIT,
Apache-2.0, BSD und ähnliche). Das Release-Bundle enthält ihre Hinweise in
`licenses/crates/`, mit einem Verzeichnis aller Crates und ihrer Lizenzen.

Die Binärdateien enthalten außerdem acht von Microsofts eigenen
redistributierbaren DirectX-DLLs (`d3dcompiler_47`, `d3dcompiler_43`,
`d3dx9_43` und `d3dx11_43`, jeweils 32- und 64-Bit), gzip-komprimiert
gespeichert (7,9 MB statt 17,9 MB). Eidos entpackt sie in das Präfix des
Spiels, wenn eine Mod oder ein Tool sie braucht. Sie bleiben unter den
Redistributionsbedingungen von Microsoft; siehe ihre
[Herkunft](../../../crates/eidos-gamefeatures/assets/PROVENANCE.md).

Das Release-Bundle enthält außerdem unter `runtimes/` die Installer für
Microsofts Visual C++ 2015-2022, den Installer der .NET 8 Desktop Runtime und das
Zip der .NET-10-Runtime, so wie Microsoft sie veröffentlicht. Ihre Bedingungen
stehen in `licenses/microsoft-runtimes/` (`vc_redist.txt`, `dotnet.txt`).

### Danksagungen

- [ModOrganizer2](https://github.com/ModOrganizer2/modorganizer) und
  [usvfs](https://github.com/ModOrganizer2/usvfs): Eidos folgt ihrem
  Verhalten, und seine MO2-Kompatibilität wurde an ihrem Quelltext geprüft
- [LOOT](https://loot.github.io/): die Sortier-Engine, über libloot
- [Fluorine-Manager](https://github.com/SulfurNitride/Fluorine-Manager),
  [Limo](https://github.com/limo-app/limo) und die anderen Linux-Manager:
  [project/landscape.md](../../../docs/project/landscape.md) vergleicht Eidos
  mit jedem von ihnen
