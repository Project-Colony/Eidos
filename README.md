<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/png/eidos-logo-1024.png">
  <img src="assets/brand/png/eidos-logo-light-1024.png" alt="Eidos logo: an E with broken bars beside a hollow lozenge" width="280">
</picture>

# Eidos

A native Linux mod manager that works like Mod Organizer 2
and never writes to your game folder.

[![Latest release](https://img.shields.io/github/v/release/Project-Colony/Eidos?label=release&color=801f2c)](https://github.com/Project-Colony/Eidos/releases/latest)
[![CI](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-801f2c)](LICENSE)
[![Platform: Linux](https://img.shields.io/badge/platform-linux-801f2c)](#installation)
[![Colony app: system](https://img.shields.io/badge/Colony-system-801f2c)](https://github.com/Project-Colony/Colony)

[Install](#installation) | [Steam launch options](#steam-launch-options) | [Supported games](#supported-games) | [Documentation](docs/README.md) | [Translations](#translations) | [Privacy](#privacy) | [Releases](https://github.com/Project-Colony/Eidos/releases)

</div>

On Linux, Mod Organizer 2 runs under Wine. Limo writes links into the game
folder, and Fluorine-Manager mounts a view of your mods that every program on
the system can see. Eidos is a native program that builds a merged view of your
mods for each launch: a FUSE mount inside a mount namespace that only the
game's processes see. Nothing is copied into the game folder, so a crash leaves
nothing to clean up. Eidos has game definitions for Skyrim, Fallout, Oblivion,
Morrowind, Starfield and Enderal, and for Stellar Blade, Stardew Valley, 7 Days
to Die and Crimson Desert.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/screenshots/main-window.png">
  <img src="assets/screenshots/main-window-light.png" alt="The Eidos main window on a Skyrim Special Edition instance. Left: the mod list in priority order, grouped under coloured separators named Essentials, User Interface and Gameplay, with the Overwrite row at the bottom. Right: the Plugins tab with the load order, each plugin's mod index and a Sort with LOOT button." width="100%">
</picture>

> [!NOTE]
> The author plays Skyrim SE through Eidos daily, with SKSE, script-extender
> preloaders, Creation Club, LOOT-sorted load orders and per-profile saves. It
> is the only game family proven in real play so far. Ten more Bethesda games
> and four others are wired and need testers (see
> [Supported games](#supported-games)). Results from those games go in the
> [issue tracker](https://github.com/Project-Colony/Eidos/issues).

## Why Eidos

- The merged view lives in a private mount namespace that only the game's
  process tree can see. Other programs, a second game included, see the real
  game folder. When the game exits or is killed, or the machine loses power,
  the namespace goes away with its processes.
- Each profile has its own `modlist.txt`, `plugins.txt`, `loadorder.txt`, INIs
  and saves, over one `mods/` folder that all profiles share. At launch the
  profile's plugin files and save folder are bind-mounted over the game's own
  paths, so switching profiles switches the load order and the saves together.
- Eidos installs no setuid helper or system daemon, and needs neither
  `sudo setcap` nor an `/etc/fuse.conf` edit. The FUSE daemon runs as your
  user for one launch and exits with the game.
- Before each run Eidos saves a snapshot of the load order. If a crash damages
  `plugins.txt`, the Diagnostics tab compares it with the snapshot, and
  *Restore the pre-session order* puts the old order back. If the game leaves
  a `plugins.txt` with every plugin switched off, Eidos keeps the profile's
  load order and shows why.
- *Test run* starts the game with the profile's mods, with no mods, or with
  only the selected enabled mods and their masters. That run's saves, INI
  changes, plugin state, Overwrite output and logs go to
  `<instance>/test-run/`, and you keep or discard each group when the game
  exits. Writes outside those, such as to the Wine registry, are not
  redirected ([Test runs](docs/guide/usage.md#test-runs)).
- Eidos indexes the read-only layers once at mount, so finding a file is one
  hash lookup instead of a check in each mod folder. On a real Skyrim SE
  instance played normally, that took save loading from about 20 seconds to 6
  or 7, and one session's directory scans from 5.6 million to 335 thousand
  ([internals/performance.md](docs/internals/performance.md)).

### How it compares

| | Eidos | MO2 via Wine | Fluorine-Manager | Limo / link deployers |
|---|---|---|---|---|
| Manager runs natively | yes | no, a Windows app in Wine | yes (Qt port) | yes |
| Game folder untouched | yes, always | yes | yes | no, links are written into it |
| Merged view visible to | the game only | the game only | the whole system | n/a |
| Crash cleanup needed | none | none | stale-mount recovery | manual un-deploy |
| Root mods (ENB, preloaders) | yes, natively | plugin required | plugin required | partial |
| Privileges required | none | none | `/etc/fuse.conf` edit | none |

[project/landscape.md](docs/project/landscape.md) has a longer table with every
Linux approach.

## Works like Mod Organizer 2

The main window has MO2's two-pane layout. The mod list on the left is in
priority order: a mod lower in the list wins its file conflicts against the
mods above it. The Overwrite row at the bottom wins against all of them. It
holds the files that the game and your tools write through the merged view.
The right pane has the Plugins tab with the load order, and the Data,
Conflicts, Overwrite, Archives, Saves, Downloads and Diagnostics tabs.
Profiles, separators, categories and the first-launch wizard work as in MO2.

Eidos reads and writes MO2's own files, so an MO2 setup carries over:

- A Wabbajack list installed with CLF3 or Jackify, or another MO2 instance,
  opens as a portable Eidos instance. Eidos reads its `mods/` folder, each
  `profiles/<name>/modlist.txt` and the plugin lists, and keeps its
  `ModOrganizer.ini`.
- Eidos edits a mod's `meta.ini` in place and keeps every key it does not
  change byte for byte, so the version, Nexus id, category and endorsement
  from MO2 come back unchanged.
- A hidden file gets MO2's `.mohidden` suffix, the category catalog is MO2's
  `categories.dat` and `nexuscatmap.dat`, and each Nexus download gets an
  MO2-format `.meta` file beside it.
- *Import from MO2*, in the profile menu, takes over an MO2 profile's mod order
  and load order (`eidos import <game> <mo2-profile>` in a terminal).
  *Import from ModOrganizer.ini*, in the Executables dialog, adds the tools of
  a Wabbajack list or MO2 instance (`eidos tool <game> import-mo2 --write`).
  `eidos export` writes MO2's CSV format.

## A launch, step by step

```mermaid
flowchart TB
    accTitle: How a launch through Eidos works
    accDescr: The store starts eidos-gui, which runs eidos play. eidos play makes a private mount namespace that holds a FUSE union of the Overwrite, the mods and the game's own Data folder at the game's Data path. The game reads the merged view and its writes land in the Overwrite. Other programs see only the real game folder, which is never written.

    STORE["Steam, Heroic or Legendary<br/>eidos-gui %command% or wrapper"]
    GUI["eidos-gui<br/>the window, mounts nothing"]
    CLI["eidos play<br/>mounts, runs the game, unmounts"]

    subgraph NS["Private mount namespace, one per launch"]
        subgraph STACK["Data union, highest layer first"]
            OW["Overwrite<br/>the writable layer"]
            MODS["Enabled mods<br/>by priority, the top one wins"]
            BASE["game Data<br/>lowest layer"]
        end
        VIEW["Merged view<br/>FUSE, at the game's own Data path"]
        GAME["Proton and the game"]
    end

    DISK[("Game folder on disk<br/>never written")]
    OTHER["Other programs<br/>file manager, backups, a second game"]

    STORE --> GUI
    GUI -->|Run| CLI
    CLI -->|creates| NS
    OW ~~~ MODS ~~~ BASE
    STACK --> VIEW
    VIEW -->|served to| GAME
    GAME -.->|new and changed files| OW
    DISK -.->|bind mount| BASE
    OTHER -->|see only| DISK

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

Burgundy boxes are parts of Eidos. The Overwrite, with the copper border, is
the only writable layer.

1. The store starts `eidos-gui` with the game's command: Steam through the
   game's launch option, Heroic or Legendary through Eidos set as the game's
   wrapper. Nothing is mounted yet.
2. *Run* starts `eidos play`, which creates a private mount namespace.
3. Inside it, `eidos play` bind-mounts the game's real Data folder into the
   instance as the lowest layer and mounts the merged view at the game's own
   Data path: the enabled mods above the Data folder in priority order, and the
   Overwrite on top as the only writable layer.
4. The profile's saves and plugin files are bind-mounted over the game's paths.
   A second union covers the game root when root mods need it.
5. Proton and the game start inside the namespace, from the command the store
   passed. Eidos never starts the game with Proton itself. When the game exits,
   the namespace and its mounts go with it.

[internals/architecture.md](docs/internals/architecture.md) explains the design
and why it uses FUSE.

## What it does

<table>
  <tr>
    <td width="50%" valign="top"><img src="assets/screenshots/conflicts-pane.png" width="100%" alt="Conflicts tab: the seven conflicting mods with how many of their contested files each one wins, then the eight contested texture files of the selected mod, Skyrim 202X, each marked wins it or loses to Cathedral Landscapes or Majestic Mountains, and one archive member conflict with its winner"><br><sub>Conflicts: each contested file and the mod that wins it</sub></td>
    <td width="50%" valign="top"><img src="assets/screenshots/executables-dialog.png" width="100%" alt="The Executables dialog with DynDOLOD selected: its path, its prerequisites with three DLLs bundled with Eidos and .NET 10 not found, Capture output into left on the Overwrite, and the Pin to top, Hide from picker and Desktop shortcut buttons"><br><sub>Executables: a tool's prerequisites and where its output goes</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/screenshots/data-pane.png" width="100%" alt="Data tab: the merged Data folder as a tree, with the mod or the Overwrite that provides each folder and file, and Reveal, View and Hide buttons on each row"><br><sub>Data: the merged view as a tree, and the mod each file comes from</sub></td>
    <td width="50%" valign="top"><img src="assets/screenshots/diagnostics-pane.png" width="100%" alt="Diagnostics tab with no problems found: cards for the game files with a Freeze this version button, the window size, FUSE passthrough, nine plugins whose record limits could not be checked, masters, generated files left in the Overwrite, the Proton version with a Rebuild prefix button, an archive no plugin loads, and the eight script-extender plugins that loaded"><br><sub>Diagnostics: what is checked before and after a run</sub></td>
  </tr>
  <tr>
    <td colspan="2" valign="top"><img src="assets/screenshots/fomod-installer-top.jpg" width="100%" alt="A FOMOD installer at step 1 of 2: a choice of 1K, 2K or 4K textures, two optional extras, a preview image of the selected option and its description"><br><sub>A FOMOD installer, with the option's image and description</sub></td>
  </tr>
</table>

### Mods and plugins

- Eidos installs simple archives, FOMOD wizards, Wrye Bash BAIN packages, OMOD
  containers with supported OBMM scripts, and anything else through a manual
  picker. Reinstalling or updating a FOMOD mod opens the wizard on the answers
  of its last install.
- Root mods (script extender preloaders, ENB, Engine Fixes) work without a
  Root Builder plugin.
- The load order has LOOT sorting built in, mod indexes as the game computes
  them, missing-master warnings, and your DLC and Creation Club content as
  unmanaged rows. Plugins that LOOT flags as dirty are cleaned by xEdit's
  QuickAutoClean into a `Cleaned plugins` mod, never in place.
- Ctrl+Z and Ctrl+Shift+Z undo and redo changes to the mod list and the load
  order. For Skyrim and Fallout 4 saves, disabling or removing a mod that one
  of the profile's three newest saves uses asks first and names the plugins.

The mod list's columns, filters and mouse gestures are in
[usage.md](docs/guide/usage.md#the-mod-list), and each tab of the window under
[The tabs](docs/guide/usage.md#the-tabs).

### Instances and profiles

- An instance is global, kept under `~/.local/share/Colony/Eidos/instances/`,
  or portable: a self-contained folder you can put anywhere and move, as with
  MO2's portable instances. The window, the Steam launch and every CLI command
  use the one you used last, and every command takes an instance's folder in
  place of a game id
  ([usage.md](docs/guide/usage.md#instances-global-and-portable)).
- Saves belong to the profile. For Skyrim and Fallout 4 saves, Eidos compares
  each save with your current plugins and offers a button that enables what it
  needs. After every session the newest saves are copied back to the prefix
  for Steam Cloud.
- An instance can run the game from a copy of its folder: a Wabbajack list's
  own copy, or the one *Freeze this version* makes, so a store update does not
  change the files the game runs
  ([usage.md](docs/guide/usage.md#game-files-the-store-install-or-a-copy)).
- A profile can carry launch variables and wrappers for its game and tool
  runs, and *Backups* keeps restore points of its mod list, load order and
  INIs. `eidos sessions` lists the recorded runs and compares one with the
  current state.
- Eidos 1.18.4 and older kept its files in `~/.config/eidos/`,
  `~/.local/share/eidos/` and `~/.local/state/`. The first launch of a newer
  version carries them across to the Colony folders listed under
  [Privacy](#privacy)
  ([internals/paths.md](docs/internals/paths.md#moving-off-the-old-layout)).

### Nexus

- Signing in to Nexus, in your browser, lets Eidos take the site's Mod Manager
  Download links, check for updates and show authors. `eidos nxm --register`,
  which `install.sh` runs for you, makes Eidos the `nxm://` handler.
- An update follows the successor chain the author set on Nexus and replaces
  the mod's folder with the new file, with a backup of the old one offered.
  The mod keeps its priority and enabled state, and the FOMOD answers stored at
  install are replayed.
- Collections install from their recipes, with resumable progress and a report
  of the steps Eidos does not support. On a free account, Eidos opens each
  missing required file's Nexus page in turn, and you press the page's download
  button ([usage.md](docs/guide/usage.md#installing-a-nexus-collection)).
- *Offline mode* (Preferences, Nexus) stops Nexus access and the daily release
  check.

### Tools

- xEdit, BodySlide, DynDOLOD and other modding tools run through the merged
  view inside the game's Wine prefix (Steam's Proton prefix, or the one Heroic
  set up). What they write lands in the Overwrite, and *Create mod...* moves it
  into a new mod.
- For Skyrim SE, Eidos finds SSEEdit, SSEEdit QuickAutoClean, PGPatcher,
  Pandora, Nemesis, FNIS, BodySlide, DynDOLOD, TexGen, xLODGen, Synthesis and
  BethINI Pie in the game folder, inside a mod, or in the tools folder you keep
  beside your games, each with the runtimes it needs. The other games have
  their own list.
- Nothing is downloaded until you install a tool's prerequisites. The release
  bundle ships Microsoft's Visual C++ 2015-2022 and .NET 8 Desktop Runtime
  installers and the .NET 10 runtime. Without the bundle, Eidos downloads the
  same files from Microsoft and checks each one against the SHA-256 built into
  Eidos.

[guide/tools.md](docs/guide/tools.md) covers each tool's setup, runtimes and
output.

### Diagnostics

The Diagnostics tab lists missing masters, archives no plugin loads, mod-list
drift and a damaged load order, and after a run, the plugins the script
extender's log lists as loaded. Other cards check the script extender against
the game version, the Steam launch option, the Proton version,
`PROTON_ENABLE_NVAPI` for DLSS, `enblocal.ini`, `vm.max_map_count` and the
crash log of the last session; [troubleshooting.md](docs/guide/troubleshooting.md#health-cards)
lists every card.

*Find the mod behind a problem* repeats test runs on half of the suspects at a
time, so 200 suspects take about 8 runs
([usage.md](docs/guide/usage.md#finding-the-mod-behind-a-problem)).
`eidos check <instance> [--json]` runs the checks that need no window and exits
with 1 when it finds a problem. *Copy report* copies a report with your home
folder written as `~` and your user name as `<user>`, and *Save tree* on the
Data tab writes the merged Data tree with the source of each file, redacted the
same way.

## Supported games

| Game | State | Notes |
|---|---|---|
| Skyrim Special Edition and Anniversary Edition | played daily | SKSE, preloaders, Creation Club, LOOT |
| Fallout 4 | wired end to end, needs testers | F4SE swapped in automatically, archive invalidation, asterisk load order, LOOT, `.fos` saves ([guide/fallout4.md](docs/guide/fallout4.md)) |
| Skyrim LE, Skyrim VR, Enderal SE, Fallout 4 VR, Starfield | wired, needs testers | |
| Fallout 3, Fallout NV, Oblivion, Morrowind | wired, needs testers | the game orders plugins by file date; Eidos sets the dates inside the mount only, one order per profile |
| Stellar Blade | wired, needs testers | Unreal `.pak` mods in `~mods` |
| Stardew Valley | wired, needs testers | SMAPI mods, with SMAPI installed separately; the Windows version under Proton only |
| 7 Days to Die | wired, needs testers | `Mods/` folders beside the game |
| Crimson Desert | wired, needs testers | code mods only (ASI, ReShade, loader DLLs in `bin64`); PAZ data mods unsupported |

A game is one TOML file, and yours can go in `~/.config/Colony/Eidos/games/`
without a rebuild ([internals/adding-games.md](docs/internals/adding-games.md)).

## Installation

You need:

- x86_64 Linux. The release binaries need glibc 2.39 or newer.
- FUSE 3: `fusermount3` on your `PATH` and a `/dev/fuse` your user can open.
- A 7-Zip binary (`7z`, `7zz` or `7za`) for mod archives.
- A Proton game that its store has started once, so that its Wine prefix
  exists. Eidos detects the Steam copy of every game under
  [Supported games](#supported-games). It also detects the GOG and Epic copies
  of Skyrim SE, the Epic copies of Fallout 3 and Fallout: New Vegas, and the
  GOG copy of Stardew Valley, which run through Heroic or Legendary.
- Unprivileged user namespaces. When a kernel setting blocks them
  (`kernel.unprivileged_userns_clone=0`, `user.max_user_namespaces=0`, or
  AppArmor's `kernel.apparmor_restrict_unprivileged_userns=1`), the launch
  error names it and gives the `sudo sysctl` command that changes it.

Then:

1. Install Eidos from Colony, or download `eidos-linux-bundle.tar.gz` from the
   [latest release](https://github.com/Project-Colony/Eidos/releases/latest),
   unpack it and run `./install.sh` (see
   [Direct binary download](#direct-binary-download)).
2. In Steam, right-click the game, open Properties, and set its Launch Options
   to the absolute path of Eidos followed by `%command%`, as in the table
   below.
3. Press Play. Eidos opens on that game's instance. Install mods, sort with
   LOOT, then press *Run* to start the game through the merged view.

| Setup | Launch option or wrapper | Guide |
|---|---|---|
| Colony | `~/.local/share/Colony/apps/Eidos/eidos-linux %command%` | [Via Colony](docs/guide/install.md#via-colony) |
| Release bundle | `~/.local/bin/eidos-gui %command%`, or `/usr/local/bin/eidos-gui %command%` after `./install.sh --system` | [A release bundle](docs/guide/install.md#a-release-bundle) |
| Arch package | `/usr/bin/eidos-gui %command%` | [Arch](docs/guide/install.md#arch) |
| Source build with `just install` | `~/.local/bin/eidos-gui %command%` | [From source](docs/guide/install.md#from-source) |
| Heroic, for the GOG and Epic copies above | In the game's settings in Heroic, a wrapper with the absolute path of `eidos-gui` (or `eidos-linux`) as the executable and no arguments | [Launching the game](docs/guide/usage.md#launching-the-game) |
| Legendary on its own | `wrapper =` and the absolute path of `eidos-gui` (or `eidos-linux`) under the game's `[<app>]` section of `~/.config/legendary/config.ini`, or under `[default]` | [Launching the game](docs/guide/usage.md#launching-the-game) |

### Via Colony (recommended)

Search for Eidos in [Colony](https://github.com/Project-Colony/Colony) and
install it. Updates arrive through the launcher. Colony installs one file,
`eidos-linux`: the window, and also the `eidos` command line when it is called
through a link named `eidos`. That file has neither the NIF model preview
helper nor the Microsoft runtimes of the release bundle. Without the helper the
preview pane shows a notice and everything else works, and Eidos downloads a
runtime from Microsoft when you install a tool's prerequisites.
[install.md](docs/guide/install.md#via-colony) explains the `eidos` link and
the Nexus download handler.

### Arch Linux

Eidos is not on the AUR. From a clone of this repository, the PKGBUILD builds
the current `main` as the `eidos-git` package:

```bash
cd packaging && makepkg -si
```

It installs `eidos`, `eidos-gui`, `eidos-nif-preview`, `eidos-fuse` and
`eidos-launch` into `/usr/bin`, with a system-wide `nxm://` handler, a desktop
entry and the icons, and depends on `fuse3`, `7zip` and `xdg-utils`. It ships
no `runtimes/` folder, so the Microsoft runtimes are downloaded when a tool
needs them. To update, run `makepkg -si` again.

### Direct binary download

Download an asset from the
[latest release](https://github.com/Project-Colony/Eidos/releases/latest):

| Asset | What it is |
|---|---|
| `eidos-linux` | the whole program in one file, as Colony installs it |
| `eidos-linux-bundle.tar.gz` | `eidos`, `eidos-gui`, the NIF preview helper, the Visual C++ 2015-2022 and .NET 8 Desktop Runtime installers and the .NET 10 runtime, icons, license notices and an installer that registers the desktop entry and the Nexus download handler |

Check the download first, as [Code signing policy](#code-signing-policy) shows,
then:

```bash
tar xzf eidos-linux-bundle.tar.gz
cd eidos-linux-bundle
./install.sh
```

The installer puts the binaries in `~/.local/bin` without sudo and copies the
bundle's `runtimes/` to `~/.local/share/Colony/Eidos/runtimes`. Its options
(`--system`, `--bindir DIR`, `--from DIR`, and `--cap` for the experimental
FUSE passthrough) are in [install.md](docs/guide/install.md#a-release-bundle).

Eidos does not update itself. To update, run the new bundle's `install.sh`
([Updating](docs/guide/install.md#updating) has the other routes). When a newer
release is out, a link to its release notes appears after Help in the menu bar;
the Release check row under [Privacy](#privacy) says when Eidos checks.

### Build from source

```bash
git clone https://github.com/Project-Colony/Eidos && cd Eidos
just build
just install
```

Requires Rust 1.100 or newer, plus `just`, CMake 3.20+ and a C++17 compiler for
the NIF preview helper. `just build` uses the release profile, with one codegen
unit and fat LTO, and `just profile=dev build` compiles faster.
[install.md](docs/guide/install.md#from-source) has the build times, the binary
sizes and the commands without `just`.

### Steam launch options

Eidos runs as the game's launch command, which is how it mounts before the game
starts. Most setups need only this line:

```
~/.local/bin/eidos-gui %command%
```

> [!IMPORTANT]
> Steam does not read your `PATH`. Write the absolute path of your install, as
> the table under [Installation](#installation) lists it. From Colony it is
> `~/.local/share/Colony/apps/Eidos/eidos-linux`.

If you open Eidos yourself instead of pressing Play, *Run* hands the game to
its store: it runs `steam -applaunch <appid>`, opens a `heroic://launch` link,
or runs `legendary launch <app>`. The store then applies the launch option or
wrapper and starts Eidos again, and you press *Run* in that window. When the
store's setting is missing, *Run* starts nothing and shows which setting to
add. With *Start the game at once when a store opens Eidos* (Preferences, off
by default), Eidos runs the Diagnostics checks and starts the game without
showing its window when nothing needs attention.

Environment variables go in front of that line. You can combine them.

| To get | Put in front of the line |
|---|---|
| DLSS with Community Shaders | `PROTON_ENABLE_NVAPI=1`. Without it DLSS does not start and no error appears; the full checklist is in [guide/graphics.md](docs/guide/graphics.md) |
| an FPS counter on screen | `DXVK_HUD=fps` |
| driver-level frame interpolation with no mod (RTX 40/50) | `NVPRESENT_ENABLE_SMOOTH_MOTION=1`, never together with Community Shaders' own frame generation |
| verbose logs for a bug report | `EIDOS_LOG=debug` (session logs land in `~/.local/share/Colony/Eidos/logs/`) |
| this launch pinned to one portable instance | `EIDOS_INSTANCE=/path/to/folder`. Without it Eidos opens the instance you last used |
| the window for one launch while *Start the game at once* is on | `EIDOS_WINDOW=1` |

For Community Shaders with DLSS and frame generation, the line becomes:

```
PROTON_ENABLE_NVAPI=1 ~/.local/bin/eidos-gui %command%
```

The same variables can go in a profile's launch variables instead, which keeps
them per profile and applies them to tool runs too
([usage.md](docs/guide/usage.md#variables-and-wrappers-per-profile)). The
mount's debugging switches (`EIDOS_FUSE_STATS`, `EIDOS_FUSE_THREADS`,
`EIDOS_FUSE_TRACE`, and the cache and index bisection toggles) are in
[troubleshooting.md](docs/guide/troubleshooting.md#diagnosing-the-vfs), and
[Why passthrough is off by default](docs/guide/troubleshooting.md#why-passthrough-is-off-by-default)
covers `EIDOS_FUSE_PASSTHROUGH`.

## Documentation

Everything is in [docs/](docs/), indexed by who is reading at
[docs/README.md](docs/README.md). The pages most people need:

| Document | What it covers |
|---|---|
| [guide/install.md](docs/guide/install.md) | getting Eidos on your machine and pointing Steam at it |
| [guide/usage.md](docs/guide/usage.md) | the CLI and the GUI, end to end |
| [guide/tools.md](docs/guide/tools.md) | xEdit, BodySlide, DynDOLOD: adding them, and the runtimes their name selects |
| [guide/fallout4.md](docs/guide/fallout4.md) | Fallout 4: why it needs no launch hack, the version branches, the NVIDIA weapon-debris crash |
| [guide/graphics.md](docs/guide/graphics.md) | Community Shaders, DLSS and frame generation: the launch option, and the settings that stop them without an error |
| [guide/troubleshooting.md](docs/guide/troubleshooting.md) | when something looks wrong: switches, counters, known issues |

[SECURITY.md](SECURITY.md) has the security policy and how to report a
vulnerability.

## Translations

The pages a player needs are translated into 15 languages. English is the
reference: when a translation disagrees with it, the English file is right.

[Français](docs/i18n/fr/README.md) | [Русский](docs/i18n/ru/README.md) | [Deutsch](docs/i18n/de/README.md) | [Español](docs/i18n/es/README.md) | [Português (BR)](docs/i18n/pt-BR/README.md) | [简体中文](docs/i18n/zh-CN/README.md) | [Polski](docs/i18n/pl/README.md) | [Italiano](docs/i18n/it/README.md) | [Українська](docs/i18n/uk/README.md) | [日本語](docs/i18n/ja/README.md) | [繁體中文](docs/i18n/zh-TW/README.md) | [Čeština](docs/i18n/cs/README.md) | [한국어](docs/i18n/ko/README.md) | [Türkçe](docs/i18n/tr/README.md) | [Nederlands](docs/i18n/nl/README.md)

Everything else is English: `docs/internals/`, `docs/project/`, `CHANGELOG.md`
and `SECURITY.md`. Each translation carries the hash of the English file it was
made from, and CI fails until an out-of-date translation is updated and
restamped ([internals/contributing.md](docs/internals/contributing.md#build-and-test)).

## Code signing policy

Every release asset is signed by the Project Colony organisation in CI, never on
a developer machine. Next to each asset on the release page:

| File | What it is |
|---|---|
| `<asset>.sig` | an ed25519 signature over the asset, made with the organisation's release key |
| `<asset>.meta` | three lines binding the asset to its file name, its sha256 and the release version |
| `<asset>.meta.sig` | an ed25519 signature over the `.meta` |

The private key is an organisation secret, used only by the shared
[sign-and-publish workflow](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/.github/workflows/sign-and-publish.yml)
in a job that builds nothing; the jobs that compile Eidos never see it.
Colony checks all three files before it installs or updates Eidos, and
refuses a release older than the one installed. To check a download yourself
with OpenSSL 3 (the same commands work for every asset):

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

How releases are built, signed and published:
[design/releases.md](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/design/releases.md#5-signing).

## Privacy

Eidos sends no telemetry, no analytics and no crash reports. It connects only to
the servers in this table, and only for the action named there. Offline mode
(Preferences, Nexus) stops every connection to Nexus and the daily release
check.

| Data | Stored or sent | Where, and why |
|---|---|---|
| Preferences, instance list, game definitions and extension manifests | stored | `~/.config/Colony/Eidos/` |
| Instances, tool runtimes, session logs | stored | `~/.local/share/Colony/Eidos/`, or the folder you chose for a portable instance |
| LOOT masterlists | stored | `~/.cache/Colony/Eidos/loot/` |
| Release check | sent | At start, at most once a day, one request to `api.github.com/repos/Project-Colony/Eidos/releases/latest`. Eidos reads the release tag only and downloads nothing. It is on by default and off in Preferences, and it is skipped in Offline mode and for a copy installed under `/usr` outside `/usr/local`, which a package manager updates. [GitHub privacy statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Nexus sign-in | sent | Signing in opens `users.nexusmods.com` in your browser, which hands the result back to a listener Eidos opens on `127.0.0.1` for that sign-in only. Eidos then trades it for tokens at `users.nexusmods.com/oauth/token` and fetches the public keys Nexus signs them with. [Nexus Mods privacy policy](https://help.nexusmods.com/article/20-privacy-policy) |
| Nexus credentials | stored | The access and refresh tokens, in `~/.config/Colony/Eidos/nexus.ini` with mode 0600. An `api_key=` line written there by an older Eidos is kept but never read. You can delete it. |
| Nexus requests | sent | `api.nexusmods.com`, when you use a Nexus feature: your account name and premium status, mod and file details, update checks, collections and download links. Your endorsements and tracked mods are read on each update check and written when you press Endorse or Track. Mod requirements, descriptions and changelogs, and collection search, go to `api.nexusmods.com/v2/graphql`. Every request carries your access token and names Eidos and its version. |
| Nexus downloads | sent | The files you ask for, from the Nexus CDN host the download link names, saved in the instance's downloads folder with an MO2-format `.meta` beside each one. |
| `nxm://` links | stored | `eidos nxm --register`, which `install.sh` runs for you, writes `~/.local/share/applications/eidos-nxm.desktop` and makes it the `nxm://` handler through `xdg-mime`, so the site's Mod Manager Download button hands its link to Eidos. The Arch package installs the same entry system-wide. |
| LOOT masterlists | sent | `raw.githubusercontent.com/loot/...`, on a game's first LOOT sort and whenever you ask for an update. Nothing of yours is sent. [GitHub privacy statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Tool runtimes | sent | Only when you install a tool's prerequisites, and only for what the release bundle did not ship (the single `eidos-linux` file and a source build ship nothing): the .NET 10 runtime from `builds.dotnet.microsoft.com` and the Visual C++ and .NET 8 installers from `download.visualstudio.microsoft.com`, each refused unless it matches the SHA-256 built into Eidos; the .NET 10 SDK, always from `builds.dotnet.microsoft.com` and checked the same way; and `winetricks` for the other prerequisites (.NET Framework 4.8, XACT, .NET 6 and 7), which downloads what it installs from Microsoft and the other hosts winetricks uses. [Microsoft privacy statement](https://www.microsoft.com/en-us/privacy/privacystatement) |
| Session logs | stored | `~/.local/share/Colony/Eidos/logs/`, mode 0600: ten sessions per instance, swept after 30 days. Your home folder is written as `~` and your user name as `<user>`, so a log can be pasted into an issue as it is. They never leave your machine unless you send them. |
| Run records | stored | `<instance>/logs/sessions/`: for each game or tool run, the profile, the enabled mods with their versions and Nexus file ids, the plugin order, a checksum of each profile INI, the game and Eidos versions, the exit code and the saves the run created. The 50 newest are kept, `eidos sessions` reads them, and `eidos pack` leaves them out. They stay on your machine. |
| Update reports | stored | `<instance>/logs/updates/<mod>.json`: what the last update or Replace changed in that mod's folder. `eidos pack` leaves them out. |
| Shortcuts | stored | `install.sh` writes `eidos.desktop` and its icons under `~/.local/share`; a tool or profile shortcut you create goes to `~/.local/share/applications`. |
| Desktop notifications | neither | Off by default. When on, they go to your desktop's notification service over D-Bus (`org.freedesktop.Notifications`) and name the job that ended. |
| Links you open | neither | Mod pages and other links open in your own browser through `xdg-open`. |
| Extensions | neither | [Extensions](docs/guide/extensions.md) you install run as their own programs on your machine. This table does not cover what they do. |

## License

Eidos's original code is GPL-3.0-or-later; see [LICENSE](LICENSE). These parts
are GPL-3.0 without the "or later" option:

- the OMOD script translations in `eidos-install`; see their
  [upstream credits](crates/eidos-install/src/install/omod/known_handlers/UPSTREAM.md);
- the `eidos-nif-preview` helper, built on the vendored nifly library; see its
  [component licenses and credits](crates/eidos-nif-preview/UPSTREAM.md);
- the `esplugin` and `libloadorder` crates the load-order code links, which
  declare `GPL-3.0`.

The other Rust crates in the binaries keep their own licenses (MIT, Apache-2.0,
BSD and similar). The release bundle carries their notices in `licenses/crates/`,
with an index of every crate and its license.

The binaries also embed eight of Microsoft's own DirectX redistributable DLLs
(`d3dcompiler_47`, `d3dcompiler_43`, `d3dx9_43` and `d3dx11_43`, 32- and
64-bit), stored gzip-compressed (7.9 MB instead of 17.9 MB). Eidos unpacks them
into the game's prefix when a mod or tool needs them. They stay under
Microsoft's redistributable terms; see their
[provenance](crates/eidos-gamefeatures/assets/PROVENANCE.md).

The release bundle also carries, under `runtimes/`, Microsoft's Visual C++
2015-2022 installers, the .NET 8 Desktop Runtime installer and the .NET 10
runtime zip, as Microsoft publishes them. Their terms are in
`licenses/microsoft-runtimes/` (`vc_redist.txt`, `dotnet.txt`).

### Credits

- [ModOrganizer2](https://github.com/ModOrganizer2/modorganizer) and
  [usvfs](https://github.com/ModOrganizer2/usvfs): Eidos follows their
  behaviour, and its MO2 compatibility was checked against their source
- [LOOT](https://loot.github.io/): the sorting engine, through libloot
- [Fluorine-Manager](https://github.com/SulfurNitride/Fluorine-Manager),
  [Limo](https://github.com/limo-app/limo) and the other Linux managers:
  [project/landscape.md](docs/project/landscape.md) compares Eidos with each of
  them
