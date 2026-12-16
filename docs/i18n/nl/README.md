<!-- eidos-i18n: source=README.md sha=38e5a9b2ca920843d915c64d86cd6b89d8719221 -->

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/brand/png/eidos-logo-1024.png">
  <img src="../../../assets/brand/png/eidos-logo-light-1024.png" alt="Logo van Eidos: een E met gebroken balken naast een holle ruit" width="280">
</picture>

# Eidos

Een native Linux-modmanager die werkt zoals Mod Organizer 2
en nooit naar je spelmap schrijft.

[![Latest release](https://img.shields.io/github/v/release/Project-Colony/Eidos?label=release&color=801f2c)](https://github.com/Project-Colony/Eidos/releases/latest)
[![CI](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-801f2c)](../../../LICENSE)
[![Platform: Linux](https://img.shields.io/badge/platform-linux-801f2c)](#installatie)
[![Colony app: system](https://img.shields.io/badge/Colony-system-801f2c)](https://github.com/Project-Colony/Colony)

[Installatie](#installatie) | [Steam-opstartopties](#steam-opstartopties) | [Ondersteunde spellen](#ondersteunde-spellen) | [Documentatie](docs/README.md) | [Vertalingen](#vertalingen) | [Privacy](#privacy) | [Releases](https://github.com/Project-Colony/Eidos/releases)

</div>

Op Linux draait Mod Organizer 2 onder Wine. Limo schrijft links in de spelmap, en
Fluorine-Manager koppelt een weergave van je mods die elk programma op het systeem
kan zien. Eidos is een native programma dat bij elke start een samengevoegde
weergave van je mods opbouwt: een FUSE-koppeling in een koppelnaamruimte die
alleen de processen van het spel zien. Er wordt niets naar de spelmap gekopieerd,
dus na een crash valt er niets op te ruimen. Eidos heeft speldefinities voor
Skyrim, Fallout, Oblivion, Morrowind, Starfield en Enderal, en voor Stellar Blade,
Stardew Valley, 7 Days to Die en Crimson Desert.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/screenshots/main-window.png">
  <img src="../../../assets/screenshots/main-window-light.png" alt="Het hoofdvenster van Eidos op een instantie van Skyrim Special Edition. Links: de modlijst in volgorde van prioriteit, gegroepeerd onder gekleurde scheidingen met de namen Essentials, User Interface en Gameplay, met de rij Overwrite onderaan. Rechts: het tabblad Plugins met de laadvolgorde, de modindex van elke plugin en een knop Sort with LOOT." width="100%">
</picture>

> [!NOTE]
> De auteur speelt Skyrim SE dagelijks via Eidos, met SKSE, preloaders van script
> extenders, Creation Club, met LOOT gesorteerde laadvolgordes en saves per
> profiel. Het is tot nu toe de enige spelfamilie die in echt spel bewezen is. Tien
> andere Bethesda-spellen en vier andere spellen zijn aangesloten en hebben testers
> nodig (zie [Ondersteunde spellen](#ondersteunde-spellen)). Resultaten met die
> spellen horen in de [issuetracker](https://github.com/Project-Colony/Eidos/issues).

## Waarom Eidos

- De samengevoegde weergave leeft in een privé-koppelnaamruimte die alleen de
  procesboom van het spel kan zien. Andere programma's, een tweede spel
  inbegrepen, zien de echte spelmap. Sluit het spel af, wordt het gedood of valt
  de stroom uit, dan verdwijnt de naamruimte met haar processen.
- Elk profiel heeft zijn eigen `modlist.txt`, `plugins.txt`, `loadorder.txt`,
  INI's en saves, boven één map `mods/` die alle profielen delen. Bij de start
  worden de pluginbestanden en de savemap van het profiel met een bind-mount over
  de eigen paden van het spel gelegd, dus van profiel wisselen wisselt de
  laadvolgorde en de saves tegelijk.
- Eidos installeert geen setuid-helper en geen systeemdaemon, en heeft geen
  `sudo setcap` en geen aanpassing van `/etc/fuse.conf` nodig. De FUSE-daemon
  draait als jouw gebruiker voor één start en eindigt met het spel.
- Vóór elke run bewaart Eidos een momentopname van de laadvolgorde. Beschadigt een
  crash `plugins.txt`, dan vergelijkt het tabblad Diagnostics het bestand met de
  momentopname, en *Restore the pre-session order* zet de oude volgorde terug.
  Laat het spel een `plugins.txt` achter waarin elke plugin uitgeschakeld is, dan
  houdt Eidos de laadvolgorde van het profiel aan en toont het waarom.
- *Test run* start het spel met de mods van het profiel, zonder mods, of alleen
  met de geselecteerde ingeschakelde mods en hun masters. De saves,
  INI-wijzigingen, pluginstatus, Overwrite-uitvoer en logs van die run gaan naar
  `<instance>/test-run/`, en als het spel stopt bewaar of verwerp je elke groep.
  Schrijfacties daarbuiten, zoals naar het Wine-register, worden niet omgeleid
  ([Testruns](docs/guide/usage.md#testruns)).
- Eidos indexeert de alleen-lezen lagen één keer bij het koppelen, dus een bestand
  vinden is één hash-opzoeking in plaats van een controle in elke modmap. Op een
  echte Skyrim SE-instantie die normaal gespeeld werd, ging het laden van een save
  daardoor van ongeveer 20 seconden naar 6 of 7, en de mapscans van één sessie van
  5,6 miljoen naar 335 duizend
  ([internals/performance.md](../../../docs/internals/performance.md), Engels).

### Hoe het zich verhoudt

| | Eidos | MO2 via Wine | Fluorine-Manager | Limo / uitrollers met links |
|---|---|---|---|---|
| Manager draait native | ja | nee, een Windows-app in Wine | ja (Qt-port) | ja |
| Spelmap onaangeroerd | ja, altijd | ja | ja | nee, er worden links in geschreven |
| Samengevoegde weergave zichtbaar voor | alleen het spel | alleen het spel | het hele systeem | n.v.t. |
| Opruimen na crash nodig | geen | geen | herstel van een dode koppeling | handmatig uitrollen ongedaan maken |
| Root-mods (ENB, preloaders) | ja, native | plugin vereist | plugin vereist | gedeeltelijk |
| Vereiste privileges | geen | geen | `/etc/fuse.conf` aanpassen | geen |

[project/landscape.md](../../../docs/project/landscape.md) (Engels) heeft een
langere tabel met elke Linux-aanpak.

## Werkt zoals Mod Organizer 2

Het hoofdvenster heeft de indeling met twee panelen van MO2. De modlijst links
staat in volgorde van prioriteit: een mod lager in de lijst wint zijn
bestandsconflicten van de mods erboven. De rij Overwrite onderaan wint van ze
allemaal. Daarin staan de bestanden die het spel en je tools via de samengevoegde
weergave schrijven. Het rechterpaneel heeft het tabblad Plugins met de
laadvolgorde, en de tabbladen Data, Conflicts, Overwrite, Archives, Saves,
Downloads en Diagnostics. Profielen, scheidingen, categorieën en de wizard bij de
eerste start werken zoals in MO2.

Eidos leest en schrijft de eigen bestanden van MO2, dus een MO2-opstelling gaat
mee:

- Een Wabbajack-lijst die met CLF3 of Jackify is geïnstalleerd, of een andere
  MO2-instantie, opent als draagbare Eidos-instantie. Eidos leest haar map
  `mods/`, elke `profiles/<name>/modlist.txt` en de pluginlijsten, en behoudt haar
  `ModOrganizer.ini`.
- Eidos bewerkt de `meta.ini` van een mod ter plekke en laat elke sleutel die het
  niet wijzigt byte voor byte staan, dus de versie, Nexus-id, categorie en
  endorsement uit MO2 komen ongewijzigd terug.
- Een verborgen bestand krijgt het achtervoegsel `.mohidden` van MO2, de
  categoriecatalogus is `categories.dat` en `nexuscatmap.dat` van MO2, en elke
  Nexus-download krijgt een `.meta`-bestand in MO2-formaat ernaast.
- *Import from MO2*, in het profielmenu, neemt de modvolgorde en laadvolgorde van
  een MO2-profiel over (`eidos import <game> <mo2-profile>` in een terminal).
  *Import from ModOrganizer.ini*, in het dialoogvenster Executables, voegt de
  tools van een Wabbajack-lijst of MO2-instantie toe
  (`eidos tool <game> import-mo2 --write`). `eidos export` schrijft het
  CSV-formaat van MO2.

## Een start, stap voor stap

```mermaid
flowchart TB
    accTitle: Hoe een start via Eidos werkt
    accDescr: De winkel start eidos-gui, dat eidos play draait. eidos play maakt een privé-koppelnaamruimte met een FUSE-unie van de Overwrite, de mods en de eigen Data-map van het spel, op het Data-pad van het spel. Het spel leest de samengevoegde weergave en zijn schrijfacties landen in de Overwrite. Andere programma's zien alleen de echte spelmap, waar nooit naar geschreven wordt.

    STORE["Steam, Heroic of Legendary<br/>eidos-gui %command% of wrapper"]
    GUI["eidos-gui<br/>het venster, koppelt niets"]
    CLI["eidos play<br/>koppelt, draait het spel, ontkoppelt"]

    subgraph NS["Privé-koppelnaamruimte, één per start"]
        subgraph STACK["Data-unie, hoogste laag eerst"]
            OW["Overwrite<br/>de beschrijfbare laag"]
            MODS["Ingeschakelde mods<br/>op prioriteit, de bovenste wint"]
            BASE["Data van het spel<br/>laagste laag"]
        end
        VIEW["Samengevoegde weergave<br/>FUSE, op het eigen Data-pad van het spel"]
        GAME["Proton en het spel"]
    end

    DISK[("Spelmap op schijf<br/>nooit beschreven")]
    OTHER["Andere programma's<br/>bestandsbeheer, back-ups, een tweede spel"]

    STORE --> GUI
    GUI -->|Run| CLI
    CLI -->|maakt| NS
    OW ~~~ MODS ~~~ BASE
    STACK --> VIEW
    VIEW -->|geleverd aan| GAME
    GAME -.->|nieuwe en gewijzigde bestanden| OW
    DISK -.->|bind-mount| BASE
    OTHER -->|zien alleen| DISK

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

Bordeauxrode vakken zijn onderdelen van Eidos. De Overwrite, met de koperen rand,
is de enige beschrijfbare laag.

1. De winkel start `eidos-gui` met de opdracht van het spel: Steam via de
   opstartoptie van het spel, Heroic of Legendary via Eidos als wrapper van het
   spel. Er is nog niets gekoppeld.
2. *Run* start `eidos play`, dat een privé-koppelnaamruimte maakt.
3. Daarin koppelt `eidos play` de echte Data-map van het spel met een bind-mount
   als laagste laag in de instantie, en koppelt het de samengevoegde weergave op
   het eigen Data-pad van het spel: de ingeschakelde mods boven de Data-map in
   volgorde van prioriteit, en de Overwrite bovenop als enige beschrijfbare laag.
4. De saves en pluginbestanden van het profiel worden met een bind-mount over de
   paden van het spel gelegd. Een tweede unie dekt de hoofdmap van het spel af
   wanneer root-mods die nodig hebben.
5. Proton en het spel starten in de naamruimte, vanuit de opdracht die de winkel
   doorgaf. Eidos start het spel nooit zelf met Proton. Als het spel stopt,
   verdwijnen de naamruimte en haar koppelingen mee.

[internals/architecture.md](../../../docs/internals/architecture.md) (Engels)
legt het ontwerp uit en waarom het FUSE gebruikt.

## Wat het doet

<table>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/conflicts-pane.png" width="100%" alt="Tabblad Conflicts: de zeven conflicterende mods met hoeveel van hun betwiste bestanden elk wint, dan de acht betwiste texturebestanden van de geselecteerde mod, Skyrim 202X, elk gemarkeerd met wins it of loses to Cathedral Landscapes of Majestic Mountains, en één conflict tussen archiefleden met de winnaar"><br><sub>Conflicts: elk betwist bestand en de mod die het wint</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/executables-dialog.png" width="100%" alt="Het dialoogvenster Executables met DynDOLOD geselecteerd: het pad, de vereisten met drie DLL's die met Eidos meekomen en .NET 10 niet gevonden, Capture output into op Overwrite gelaten, en de knoppen Pin to top, Hide from picker en Desktop shortcut"><br><sub>Executables: de vereisten van een tool en waar de uitvoer heen gaat</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/data-pane.png" width="100%" alt="Tabblad Data: de samengevoegde Data-map als boom, met de mod of de Overwrite die elke map en elk bestand levert, en knoppen Reveal, View en Hide op elke rij"><br><sub>Data: de samengevoegde weergave als boom, en de mod waar elk bestand vandaan komt</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/diagnostics-pane.png" width="100%" alt="Tabblad Diagnostics zonder gevonden problemen: kaarten voor de spelbestanden met een knop Freeze this version, de venstergrootte, FUSE-passthrough, negen plugins waarvan de recordlimieten niet gecontroleerd konden worden, masters, gegenereerde bestanden die in de Overwrite achterbleven, de Proton-versie met een knop Rebuild prefix, een archief dat geen plugin laadt, en de acht plugins van de script extender die geladen werden"><br><sub>Diagnostics: wat er vóór en na een run gecontroleerd wordt</sub></td>
  </tr>
  <tr>
    <td colspan="2" valign="top"><img src="../../../assets/screenshots/fomod-installer-top.jpg" width="100%" alt="Een FOMOD-installatieprogramma bij stap 1 van 2: een keuze tussen 1K-, 2K- of 4K-textures, twee optionele extra's, een voorbeeldafbeelding van de gekozen optie en de beschrijving ervan"><br><sub>Een FOMOD-installatieprogramma, met de afbeelding en beschrijving van de optie</sub></td>
  </tr>
</table>

### Mods en plugins

- Eidos installeert simpele archieven, FOMOD-wizards, BAIN-pakketten van Wrye
  Bash, OMOD-containers met ondersteunde OBMM-scripts, en al het andere via een
  handmatige kiezer. Een FOMOD-mod opnieuw installeren of bijwerken opent de wizard
  op de antwoorden van zijn laatste installatie.
- Root-mods (preloaders van script extenders, ENB, Engine Fixes) werken zonder
  Root Builder-plugin.
- De laadvolgorde heeft LOOT-sortering ingebouwd, modindexen zoals het spel ze
  berekent, waarschuwingen voor ontbrekende masters, en je DLC- en Creation
  Club-inhoud als onbeheerde rijen. Plugins die LOOT als vuil markeert, worden door
  de QuickAutoClean van xEdit opgeschoond in een mod `Cleaned plugins`, nooit ter
  plekke.
- Ctrl+Z en Ctrl+Shift+Z maken wijzigingen in de modlijst en de laadvolgorde
  ongedaan en voeren ze opnieuw uit. Bij saves van Skyrim en Fallout 4 vraagt het
  uitschakelen of verwijderen van een mod die een van de drie nieuwste saves van
  het profiel gebruikt eerst om bevestiging, en noemt het de plugins.

De kolommen, filters en muisgebaren van de modlijst staan in
[usage.md](docs/guide/usage.md#de-modlijst), en elk tabblad van het venster onder
[De tabbladen](docs/guide/usage.md#de-tabbladen).

### Instanties en profielen

- Een instantie is globaal, bewaard onder `~/.local/share/Colony/Eidos/instances/`,
  of draagbaar: een op zichzelf staande map die je overal kunt neerzetten en
  verplaatsen, zoals de draagbare instanties van MO2. Het venster, de Steam-start
  en elke CLI-opdracht gebruiken degene die je het laatst gebruikt hebt, en elke
  opdracht neemt de map van een instantie aan in plaats van een spel-id
  ([usage.md](docs/guide/usage.md#instanties-globaal-en-draagbaar)).
- Saves horen bij het profiel. Bij saves van Skyrim en Fallout 4 vergelijkt Eidos
  elke save met je huidige plugins en biedt het een knop die inschakelt wat de
  save nodig heeft. Na elke sessie worden de nieuwste saves teruggekopieerd naar
  het prefix voor Steam Cloud.
- Een instantie kan het spel draaien vanuit een kopie van de spelmap: de eigen
  kopie van een Wabbajack-lijst, of die welke *Freeze this version* maakt, zodat
  een winkelupdate de bestanden die het spel draait niet verandert
  ([usage.md](docs/guide/usage.md#spelbestanden-de-winkelinstallatie-of-een-kopie)).
- Een profiel kan startvariabelen en wrappers bevatten voor zijn spel- en
  toolruns, en *Backups* bewaart herstelpunten van zijn modlijst, laadvolgorde en
  INI's. `eidos sessions` toont de vastgelegde runs en vergelijkt er een met de
  huidige staat.
- Eidos 1.18.4 en ouder bewaarde zijn bestanden in `~/.config/eidos/`,
  `~/.local/share/eidos/` en `~/.local/state/`. De eerste start van een nieuwere
  versie verhuist ze naar de Colony-mappen die onder [Privacy](#privacy) staan
  ([internals/paths.md](../../../docs/internals/paths.md#moving-off-the-old-layout), Engels).

### Nexus

- Aanmelden bij Nexus, in je browser, laat Eidos de Mod Manager Download-links van
  de site aannemen, updates controleren en auteurs tonen. `eidos nxm --register`,
  dat `install.sh` voor je uitvoert, maakt Eidos de handler voor `nxm://`.
- Een update volgt de opvolgerketen die de auteur op Nexus instelde en vervangt de
  map van de mod door het nieuwe bestand, met een aangeboden back-up van de oude.
  De mod behoudt zijn prioriteit en of hij aanstaat, en de FOMOD-antwoorden die bij
  de installatie zijn opgeslagen worden opnieuw afgespeeld.
- Collecties worden geïnstalleerd vanuit hun recepten, met hervatbare voortgang en
  een rapport van de stappen die Eidos niet ondersteunt. Met een gratis account
  opent Eidos de Nexus-pagina van elk ontbrekend vereist bestand om de beurt, en
  druk jij op de downloadknop van de pagina
  ([usage.md](docs/guide/usage.md#een-nexus-collectie-installeren)).
- *Offline mode* (Preferences, Nexus) stopt de toegang tot Nexus en de dagelijkse
  releasecontrole.

### Tools

- xEdit, BodySlide, DynDOLOD en andere modtools draaien door de samengevoegde
  weergave binnen het Wine-prefix van het spel (het Proton-prefix van Steam, of dat
  wat Heroic heeft ingericht). Wat ze schrijven landt in de Overwrite, en
  *Create mod...* verplaatst het naar een nieuwe mod.
- Voor Skyrim SE vindt Eidos SSEEdit, SSEEdit QuickAutoClean, PGPatcher, Pandora,
  Nemesis, FNIS, BodySlide, DynDOLOD, TexGen, xLODGen, Synthesis en BethINI Pie in
  de spelmap, in een mod, of in de toolsmap die je naast je spellen bewaart, elk
  met de runtimes die het nodig heeft. De andere spellen hebben hun eigen lijst.
- Er wordt niets gedownload tot je de vereisten van een tool installeert. De
  releasebundel levert de installatieprogramma's van Visual C++ 2015-2022 en de
  .NET 8 Desktop Runtime van Microsoft mee, plus de .NET 10-runtime. Zonder de
  bundel downloadt Eidos dezelfde bestanden van Microsoft en controleert het elk
  bestand tegen de SHA-256 die in Eidos is ingebouwd.

[guide/tools.md](docs/guide/tools.md) behandelt per tool de instelling, de
runtimes en de uitvoer.

### Diagnostics

Het tabblad Diagnostics toont ontbrekende masters, archieven die geen plugin
laadt, drift in de modlijst en een beschadigde laadvolgorde, en na een run de
plugins die het log van de script extender als geladen opgeeft. Andere kaarten
controleren de script extender tegen de spelversie, de Steam-opstartoptie, de
Proton-versie, `PROTON_ENABLE_NVAPI` voor DLSS, `enblocal.ini`,
`vm.max_map_count` en het crashlog van de laatste sessie;
[troubleshooting.md](docs/guide/troubleshooting.md#health-kaarten) somt elke kaart
op.

*Find the mod behind a problem* herhaalt testruns met telkens de helft van de
verdachten, dus 200 verdachten kosten ongeveer 8 runs
([usage.md](docs/guide/usage.md#de-mod-achter-een-probleem-vinden)).
`eidos check <instance> [--json]` draait de controles die geen venster nodig
hebben en sluit af met 1 wanneer het een probleem vindt. *Copy report* kopieert
een rapport met je thuismap geschreven als `~` en je gebruikersnaam als `<user>`,
en *Save tree* op het tabblad Data schrijft de samengevoegde Data-boom met de bron
van elk bestand, op dezelfde manier geredigeerd.

## Ondersteunde spellen

| Spel | Stand | Opmerkingen |
|---|---|---|
| Skyrim Special Edition en Anniversary Edition | dagelijks gespeeld | SKSE, preloaders, Creation Club, LOOT |
| Fallout 4 | van begin tot eind aangesloten, testers nodig | F4SE automatisch in de plaats gezet, archiefinvalidatie, laadvolgorde met asterisken, LOOT, `.fos`-saves ([guide/fallout4.md](docs/guide/fallout4.md)) |
| Skyrim LE, Skyrim VR, Enderal SE, Fallout 4 VR, Starfield | aangesloten, testers nodig | |
| Fallout 3, Fallout NV, Oblivion, Morrowind | aangesloten, testers nodig | het spel ordent plugins op bestandsdatum; Eidos zet de datums alleen binnen de koppeling, één volgorde per profiel |
| Stellar Blade | aangesloten, testers nodig | Unreal-`.pak`-mods in `~mods` |
| Stardew Valley | aangesloten, testers nodig | SMAPI-mods, met SMAPI apart geïnstalleerd; alleen de Windows-versie onder Proton |
| 7 Days to Die | aangesloten, testers nodig | `Mods/`-mappen naast het spel |
| Crimson Desert | aangesloten, testers nodig | alleen codemods (ASI, ReShade, loader-DLL's in `bin64`); PAZ-datamods niet ondersteund |

Een spel is één TOML-bestand, en het jouwe kan zonder opnieuw te bouwen in
`~/.config/Colony/Eidos/games/`
([internals/adding-games.md](../../../docs/internals/adding-games.md), Engels).

## Installatie

Je hebt nodig:

- x86_64-Linux. De releasebinaries vereisen glibc 2.39 of nieuwer.
- FUSE 3: `fusermount3` in je `PATH` en een `/dev/fuse` die je gebruiker kan
  openen.
- Een 7-Zip-programma (`7z`, `7zz` of `7za`) voor modarchieven.
- Een Proton-spel dat zijn winkel één keer gestart heeft, zodat het Wine-prefix
  bestaat. Eidos herkent de Steam-kopie van elk spel onder
  [Ondersteunde spellen](#ondersteunde-spellen). Het herkent ook de GOG- en
  Epic-kopieën van Skyrim SE, de Epic-kopieën van Fallout 3 en Fallout: New Vegas,
  en de GOG-kopie van Stardew Valley, die via Heroic of Legendary draaien.
- Gebruikersnaamruimten zonder privileges. Blokkeert een kernelinstelling ze
  (`kernel.unprivileged_userns_clone=0`, `user.max_user_namespaces=0`, of
  `kernel.apparmor_restrict_unprivileged_userns=1` van AppArmor), dan noemt de
  startfout die instelling en geeft hij de `sudo sysctl`-opdracht die haar
  wijzigt.

Daarna:

1. Installeer Eidos vanuit Colony, of download `eidos-linux-bundle.tar.gz` van de
   [nieuwste release](https://github.com/Project-Colony/Eidos/releases/latest),
   pak het uit en draai `./install.sh` (zie
   [Binair bestand direct downloaden](#binair-bestand-direct-downloaden)).
2. Klik in Steam met rechts op het spel, open Eigenschappen en zet de
   Opstartopties op het absolute pad van Eidos gevolgd door `%command%`, zoals in
   de tabel hieronder.
3. Druk op Spelen. Eidos opent op de instantie van dat spel. Installeer mods,
   sorteer met LOOT en druk dan op *Run* om het spel via de samengevoegde
   weergave te starten.

| Opstelling | Opstartoptie of wrapper | Gids |
|---|---|---|
| Colony | `~/.local/share/Colony/apps/Eidos/eidos-linux %command%` | [Via Colony](docs/guide/install.md#via-colony) |
| Releasebundel | `~/.local/bin/eidos-gui %command%`, of `/usr/local/bin/eidos-gui %command%` na `./install.sh --system` | [Een releasebundel](docs/guide/install.md#een-releasebundel) |
| Arch-pakket | `/usr/bin/eidos-gui %command%` | [Arch](docs/guide/install.md#arch) |
| Build uit de broncode met `just install` | `~/.local/bin/eidos-gui %command%` | [Vanaf de broncode](docs/guide/install.md#vanaf-de-broncode) |
| Heroic, voor de GOG- en Epic-kopieën hierboven | In de instellingen van het spel in Heroic een wrapper met het absolute pad van `eidos-gui` (of `eidos-linux`) als programma en zonder argumenten | [Het spel starten](docs/guide/usage.md#het-spel-starten) |
| Legendary op zichzelf | `wrapper =` en het absolute pad van `eidos-gui` (of `eidos-linux`) onder de sectie `[<app>]` van het spel in `~/.config/legendary/config.ini`, of onder `[default]` | [Het spel starten](docs/guide/usage.md#het-spel-starten) |

### Via Colony (aanbevolen)

Zoek naar Eidos in [Colony](https://github.com/Project-Colony/Colony) en
installeer het. Updates komen binnen via de launcher. Colony installeert één
bestand, `eidos-linux`: het venster, en ook de opdrachtregel `eidos` wanneer het
aangeroepen wordt via een link met de naam `eidos`. Dat bestand bevat noch het
hulpprogramma voor NIF-modelvoorvertoning noch de Microsoft-runtimes van de
releasebundel. Zonder het hulpprogramma toont het voorvertoningspaneel een
melding en werkt al het andere, en Eidos downloadt een runtime van Microsoft
wanneer je de vereisten van een tool installeert.
[install.md](docs/guide/install.md#via-colony) legt de link `eidos` en de
downloadhandler van Nexus uit.

### Arch Linux

Eidos staat niet in de AUR. Vanuit een kloon van deze repository bouwt de
PKGBUILD de huidige `main` als het pakket `eidos-git`:

```bash
cd packaging && makepkg -si
```

Het installeert `eidos`, `eidos-gui`, `eidos-nif-preview`, `eidos-fuse` en
`eidos-launch` in `/usr/bin`, met een systeembrede `nxm://`-handler, een
bureaubladitem en de pictogrammen, en hangt af van `fuse3`, `7zip` en
`xdg-utils`. Het levert geen map `runtimes/` mee, dus de Microsoft-runtimes
worden gedownload wanneer een tool ze nodig heeft. Draai `makepkg -si` opnieuw om
bij te werken.

### Binair bestand direct downloaden

Download een bestand van de
[nieuwste release](https://github.com/Project-Colony/Eidos/releases/latest):

| Bestand | Wat het is |
|---|---|
| `eidos-linux` | het hele programma in één bestand, zoals Colony het installeert |
| `eidos-linux-bundle.tar.gz` | `eidos`, `eidos-gui`, het hulpprogramma voor NIF-voorvertoningen, de installatieprogramma's van Visual C++ 2015-2022 en de .NET 8 Desktop Runtime en de .NET 10-runtime, pictogrammen, licentiekennisgevingen en een installatieprogramma dat het bureaubladitem en de downloadhandler van Nexus registreert |

Controleer de download eerst, zoals het
[beleid voor codeondertekening](#beleid-voor-codeondertekening) laat zien, en
daarna:

```bash
tar xzf eidos-linux-bundle.tar.gz
cd eidos-linux-bundle
./install.sh
```

Het installatieprogramma zet de binaire bestanden zonder sudo in `~/.local/bin`
en kopieert de map `runtimes/` van de bundel naar
`~/.local/share/Colony/Eidos/runtimes`. De opties ervan (`--system`,
`--bindir DIR`, `--from DIR`, en `--cap` voor de experimentele FUSE-passthrough)
staan in [install.md](docs/guide/install.md#een-releasebundel).

Eidos werkt zichzelf niet bij. Draai `install.sh` van de nieuwe bundel om bij te
werken ([Bijwerken](docs/guide/install.md#bijwerken) noemt de andere manieren).
Is er een nieuwere release, dan verschijnt na Help in de menubalk een link naar
de release-opmerkingen; de rij Releasecontrole onder [Privacy](#privacy) zegt
wanneer Eidos controleert.

### Bouwen vanuit de broncode

```bash
git clone https://github.com/Project-Colony/Eidos && cd Eidos
just build
just install
```

Vereist Rust 1.100 of nieuwer, plus `just`, CMake 3.20+ en een C++17-compiler
voor het hulpprogramma voor NIF-voorvertoningen. `just build` gebruikt het
releaseprofiel, met één codegenerator-eenheid en fat LTO, en
`just profile=dev build` compileert sneller.
[install.md](docs/guide/install.md#vanaf-de-broncode) geeft de buildtijden, de
grootte van de binaire bestanden en de opdrachten zonder `just`.

### Steam-opstartopties

Eidos draait als de startopdracht van het spel, en zo koppelt het voordat het
spel begint. De meeste opstellingen hebben alleen deze regel nodig:

```
~/.local/bin/eidos-gui %command%
```

> [!IMPORTANT]
> Steam leest je `PATH` niet. Schrijf het absolute pad van je installatie, zoals
> de tabel onder [Installatie](#installatie) het opgeeft. Vanuit Colony is dat
> `~/.local/share/Colony/apps/Eidos/eidos-linux`.

Open je Eidos zelf in plaats van op Spelen te drukken, dan geeft *Run* het spel
door aan zijn winkel: het draait `steam -applaunch <appid>`, opent een
`heroic://launch`-link, of draait `legendary launch <app>`. De winkel past dan de
opstartoptie of wrapper toe en start Eidos opnieuw, en je drukt op *Run* in dat
venster. Ontbreekt de instelling in de winkel, dan start *Run* niets en toont het
welke instelling je moet toevoegen. Met
*Start the game at once when a store opens Eidos* (Preferences, standaard uit)
draait Eidos de Diagnostics-controles en start het het spel zonder zijn venster
te tonen wanneer niets aandacht nodig heeft.

Omgevingsvariabelen komen vóór die regel. Je kunt ze combineren.

| Om te krijgen | Zet vóór de regel |
|---|---|
| DLSS met Community Shaders | `PROTON_ENABLE_NVAPI=1`. Zonder deze variabele start DLSS niet en verschijnt er geen fout; de volledige checklist staat in [guide/graphics.md](docs/guide/graphics.md) |
| een fps-teller op het scherm | `DXVK_HUD=fps` |
| frame-interpolatie op driverniveau zonder mod (RTX 40/50) | `NVPRESENT_ENABLE_SMOOTH_MOTION=1`, nooit samen met de eigen frame generation van Community Shaders |
| uitgebreide logs voor een bugrapport | `EIDOS_LOG=debug` (sessielogs belanden in `~/.local/share/Colony/Eidos/logs/`) |
| deze start vastgepind op één draagbare instantie | `EIDOS_INSTANCE=/path/to/folder`. Zonder deze variabele opent Eidos de instantie die je het laatst gebruikt hebt |
| het venster voor één start terwijl *Start the game at once* aan staat | `EIDOS_WINDOW=1` |

Voor Community Shaders met DLSS en frame generation wordt de regel:

```
PROTON_ENABLE_NVAPI=1 ~/.local/bin/eidos-gui %command%
```

Dezelfde variabelen kunnen ook in de startvariabelen van een profiel, wat ze per
profiel houdt en ze ook op toolruns toepast
([usage.md](docs/guide/usage.md#variabelen-en-wrappers-per-profiel)). De
debugschakelaars van de koppeling (`EIDOS_FUSE_STATS`, `EIDOS_FUSE_THREADS`,
`EIDOS_FUSE_TRACE`, en de bisectieschakelaars voor cache en index) staan in
[troubleshooting.md](docs/guide/troubleshooting.md#de-vfs-diagnosticeren), en
[Waarom passthrough standaard uit staat](docs/guide/troubleshooting.md#waarom-passthrough-standaard-uit-staat)
behandelt `EIDOS_FUSE_PASSTHROUGH`.

## Documentatie

Alles staat in [docs/](docs/), op lezer ingedeeld in
[docs/README.md](docs/README.md). De pagina's die de meeste mensen nodig hebben:

| Document | Waar het over gaat |
|---|---|
| [guide/install.md](docs/guide/install.md) | Eidos op je machine krijgen en Steam ernaar laten wijzen |
| [guide/usage.md](docs/guide/usage.md) | de CLI en de GUI, van begin tot eind |
| [guide/tools.md](docs/guide/tools.md) | xEdit, BodySlide, DynDOLOD: ze toevoegen, en de runtimes die hun naam kiest |
| [guide/fallout4.md](docs/guide/fallout4.md) | Fallout 4: waarom het geen starttruc nodig heeft, de versietakken, de crash door wapenpuin op NVIDIA |
| [guide/graphics.md](docs/guide/graphics.md) | Community Shaders, DLSS en frame generation: de opstartoptie, en de instellingen die ze zonder foutmelding tegenhouden |
| [guide/troubleshooting.md](docs/guide/troubleshooting.md) | wanneer iets niet klopt: schakelaars, tellers, bekende problemen |

[SECURITY.md](../../../SECURITY.md) (Engels) bevat het beveiligingsbeleid en hoe
je een kwetsbaarheid meldt.

## Vertalingen

De pagina's die een speler nodig heeft, zijn in 15 talen vertaald. Het Engels is
de referentie: als een vertaling het ermee oneens is, heeft het Engelse bestand
gelijk.

[Français](../fr/README.md) | [Русский](../ru/README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | [Português (BR)](../pt-BR/README.md) | [简体中文](../zh-CN/README.md) | [Polski](../pl/README.md) | [Italiano](../it/README.md) | [Українська](../uk/README.md) | [日本語](../ja/README.md) | [繁體中文](../zh-TW/README.md) | [Čeština](../cs/README.md) | [한국어](../ko/README.md) | [Türkçe](../tr/README.md) | [Nederlands](README.md)

Al het andere is Engels: `docs/internals/`, `docs/project/`, `CHANGELOG.md` en
`SECURITY.md`. Elke vertaling draagt de hash van het Engelse bestand waaruit ze
gemaakt is, en de CI faalt tot een verouderde vertaling is bijgewerkt en opnieuw
gestempeld ([internals/contributing.md](../../../docs/internals/contributing.md#build-and-test), Engels).

## Beleid voor codeondertekening

Elk releasebestand wordt in de CI ondertekend door de organisatie Project Colony,
nooit op de machine van een ontwikkelaar. Naast elk bestand op de releasepagina:

| Bestand | Wat het is |
|---|---|
| `<asset>.sig` | een ed25519-handtekening over het bestand, gemaakt met de releasesleutel van de organisatie |
| `<asset>.meta` | drie regels die het bestand binden aan zijn bestandsnaam, zijn sha256 en de releaseversie |
| `<asset>.meta.sig` | een ed25519-handtekening over de `.meta` |

De privésleutel is een geheim van de organisatie, dat alleen gebruikt wordt door de gedeelde
[sign-and-publish-workflow](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/.github/workflows/sign-and-publish.yml)
in een job die niets bouwt; de jobs die Eidos compileren krijgen hem nooit te zien.
Colony controleert alle drie de bestanden voordat het Eidos installeert of bijwerkt,
en weigert een release die ouder is dan de geïnstalleerde. Om een download zelf te
controleren met OpenSSL 3 (dezelfde opdrachten werken voor elk bestand):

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

Hoe releases gebouwd, ondertekend en gepubliceerd worden:
[design/releases.md](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/design/releases.md#5-signing).

## Privacy

Eidos verstuurt geen telemetrie, geen analysegegevens en geen crashrapporten. Het maakt alleen verbinding met de servers in deze tabel, en alleen voor de handeling die daar genoemd wordt.
Offline mode (Preferences, Nexus) stopt elke verbinding met Nexus en de dagelijkse releasecontrole.

| Gegevens | Opgeslagen of verstuurd | Waar, en waarom |
|---|---|---|
| Voorkeuren, instantielijst, speldefinities en extensiemanifesten | opgeslagen | `~/.config/Colony/Eidos/` |
| Instanties, tool-runtimes, sessielogs | opgeslagen | `~/.local/share/Colony/Eidos/`, of de map die je voor een draagbare instantie gekozen hebt |
| LOOT-masterlists | opgeslagen | `~/.cache/Colony/Eidos/loot/` |
| Releasecontrole | verstuurd | Bij de start, hooguit eens per dag, één verzoek aan `api.github.com/repos/Project-Colony/Eidos/releases/latest`. Eidos leest alleen de releasetag en downloadt niets. Het staat standaard aan en uit in Preferences, en wordt overgeslagen in offlinemodus en voor een kopie die onder `/usr` buiten `/usr/local` is geïnstalleerd, die een pakketbeheerder bijwerkt. [Privacyverklaring van GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Aanmelden bij Nexus | verstuurd | Aanmelden opent `users.nexusmods.com` in je browser, die het resultaat teruggeeft aan een luisteraar die Eidos alleen voor die aanmelding op `127.0.0.1` opent. Eidos ruilt het daarna in voor tokens bij `users.nexusmods.com/oauth/token` en haalt de publieke sleutels op waarmee Nexus ze ondertekent. [Privacybeleid van Nexus Mods](https://help.nexusmods.com/article/20-privacy-policy) |
| Nexus-inloggegevens | opgeslagen | De access- en refreshtokens, in `~/.config/Colony/Eidos/nexus.ini` met modus 0600. Een regel `api_key=` die een oudere Eidos daar geschreven heeft, blijft staan maar wordt nooit gelezen. Je kunt hem verwijderen. |
| Nexus-verzoeken | verstuurd | `api.nexusmods.com`, wanneer je een Nexus-functie gebruikt: je accountnaam en premiumstatus, details van mods en bestanden, updatecontroles, collecties en downloadlinks. Je endorsements en gevolgde mods worden bij elke updatecontrole gelezen en geschreven wanneer je op Endorse of Track drukt. Modvereisten, beschrijvingen en changelogs, en het zoeken naar collecties, gaan naar `api.nexusmods.com/v2/graphql`. Elk verzoek draagt je access-token en noemt Eidos en zijn versie. |
| Nexus-downloads | verstuurd | De bestanden waar je om vraagt, van de CDN-host van Nexus die de downloadlink noemt, opgeslagen in de downloadmap van de instantie met naast elk ervan een `.meta` in MO2-formaat. |
| `nxm://`-links | opgeslagen | `eidos nxm --register`, dat `install.sh` voor je uitvoert, schrijft `~/.local/share/applications/eidos-nxm.desktop` en maakt dat via `xdg-mime` de handler voor `nxm://`, zodat de knop Mod Manager Download van de site zijn link aan Eidos geeft. Het Arch-pakket installeert hetzelfde item systeembreed. |
| LOOT-masterlists | verstuurd | `raw.githubusercontent.com/loot/...`, bij de eerste LOOT-sortering van een spel en telkens wanneer je om een update vraagt. Er wordt niets van jou verstuurd. [Privacyverklaring van GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Tool-runtimes | verstuurd | Alleen wanneer je de vereisten van een tool installeert, en alleen voor wat de releasebundel niet meeleverde (het losse bestand `eidos-linux` en een build uit de broncode leveren niets mee): de .NET 10-runtime van `builds.dotnet.microsoft.com` en de installatieprogramma's van Visual C++ en .NET 8 van `download.visualstudio.microsoft.com`, elk geweigerd tenzij het overeenkomt met de SHA-256 die in Eidos is ingebouwd; de .NET 10 SDK, altijd van `builds.dotnet.microsoft.com` en op dezelfde manier gecontroleerd; en `winetricks` voor de overige vereisten (.NET Framework 4.8, XACT, .NET 6 en 7), dat wat het installeert downloadt van Microsoft en de andere hosts die winetricks gebruikt. [Privacyverklaring van Microsoft](https://www.microsoft.com/en-us/privacy/privacystatement) |
| Sessielogs | opgeslagen | `~/.local/share/Colony/Eidos/logs/`, modus 0600: tien sessies per instantie, opgeruimd na 30 dagen. Je thuismap wordt geschreven als `~` en je gebruikersnaam als `<user>`, zodat een log zoals het is in een issue geplakt kan worden. Ze verlaten je machine nooit, tenzij je ze zelf verstuurt. |
| Runverslagen | opgeslagen | `<instance>/logs/sessions/`: per spel- of toolrun het profiel, de ingeschakelde mods met hun versies en Nexus-bestands-id's, de pluginvolgorde, een checksum van elke profiel-INI, de versies van het spel en van Eidos, de exitcode en de saves die de run aanmaakte. De 50 nieuwste blijven bewaard, `eidos sessions` leest ze, en `eidos pack` laat ze weg. Ze blijven op je machine. |
| Updateverslagen | opgeslagen | `<instance>/logs/updates/<mod>.json`: wat de laatste update of Replace in de map van die mod veranderde. `eidos pack` laat ze weg. |
| Snelkoppelingen | opgeslagen | `install.sh` schrijft `eidos.desktop` en zijn pictogrammen onder `~/.local/share`; een snelkoppeling naar een tool of profiel die je maakt, komt in `~/.local/share/applications`. |
| Desktopmeldingen | geen van beide | Standaard uit. Wanneer aan, gaan ze via D-Bus (`org.freedesktop.Notifications`) naar de meldingsservice van je desktop en noemen ze de taak die eindigde. |
| Links die je opent | geen van beide | Modpagina's en andere links openen in je eigen browser via `xdg-open`. |
| Extensies | geen van beide | [Extensies](docs/guide/extensions.md) die je installeert, draaien als eigen programma's op je machine. Deze tabel dekt niet wat ze doen. |

## Licentie

De oorspronkelijke code van Eidos valt onder GPL-3.0-or-later; zie [LICENSE](../../../LICENSE). Deze onderdelen vallen onder GPL-3.0 zonder de optie "or later":

- de vertalingen van OMOD-scripts in `eidos-install`; zie hun
  [vermelding van de oorspronkelijke auteurs](../../../crates/eidos-install/src/install/omod/known_handlers/UPSTREAM.md);
- het hulpprogramma `eidos-nif-preview`, gebouwd op de meegeleverde bibliotheek nifly; zie de [licenties en auteursvermeldingen van zijn onderdelen](../../../crates/eidos-nif-preview/UPSTREAM.md);
- de crates `esplugin` en `libloadorder` waartegen de laadvolgordecode linkt, die `GPL-3.0` opgeven.

De andere Rust-crates in de binaire bestanden behouden hun eigen licenties (MIT, Apache-2.0, BSD en dergelijke). De releasebundel bevat hun vermeldingen in `licenses/crates/`, met een index van elke crate en zijn licentie.

De binaire bestanden bevatten ook acht herdistribueerbare DirectX-DLL's van Microsoft zelf (`d3dcompiler_47`, `d3dcompiler_43`, `d3dx9_43` en `d3dx11_43`, 32- en 64-bits), gzip-gecomprimeerd opgeslagen
(7,9 MB in plaats van 17,9 MB). Eidos pakt ze uit in het prefix van het spel wanneer een mod of tool ze nodig heeft. Ze blijven onder de herdistributievoorwaarden van Microsoft vallen; zie hun
[herkomst](../../../crates/eidos-gamefeatures/assets/PROVENANCE.md).

De releasebundel bevat onder `runtimes/` ook de installatieprogramma's van Visual C++ 2015-2022 van Microsoft, het installatieprogramma van de .NET 8 Desktop Runtime en de zip van de .NET 10-runtime, zoals Microsoft ze publiceert.
Hun voorwaarden staan in `licenses/microsoft-runtimes/` (`vc_redist.txt`, `dotnet.txt`).

### Met dank aan

- [ModOrganizer2](https://github.com/ModOrganizer2/modorganizer) en
  [usvfs](https://github.com/ModOrganizer2/usvfs): Eidos volgt hun gedrag, en de
  MO2-compatibiliteit is tegen hun broncode gecontroleerd
- [LOOT](https://loot.github.io/): de sorteermotor, via libloot
- [Fluorine-Manager](https://github.com/SulfurNitride/Fluorine-Manager),
  [Limo](https://github.com/limo-app/limo) en de andere Linux-managers:
  [project/landscape.md](../../../docs/project/landscape.md) (Engels) vergelijkt
  Eidos met elk ervan
