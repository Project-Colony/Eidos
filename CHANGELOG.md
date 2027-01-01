# Changelog

## [1.25.2](https://github.com/Project-Colony/Eidos/compare/v1.25.1...v1.25.2) (2027-01-01)


### Fixes

* **deps:** bump smallvec from 1.16.6 to 1.16.8 ([#178](https://github.com/Project-Colony/Eidos/issues/178)) ([e60750a](https://github.com/Project-Colony/Eidos/commit/e60750aef9812e86e56ce4e3e042e2202e3b9a14))
* **deps:** bump the cargo-minor group with 10 updates ([#176](https://github.com/Project-Colony/Eidos/issues/176)) ([56d81bc](https://github.com/Project-Colony/Eidos/commit/56d81bce596db0dc73b538dd61fdbd31cf028676))
* **deps:** bump zbus_macros from 5.19.2 to 5.19.3 ([#180](https://github.com/Project-Colony/Eidos/issues/180)) ([022e99e](https://github.com/Project-Colony/Eidos/commit/022e99e71637a223eb10cf6269ecb43010a707bc))

## [1.25.1](https://github.com/Project-Colony/Eidos/compare/v1.25.0...v1.25.1) (2026-12-31)


### Fixes

* **deps:** bump fuser from 0.19.0 to 0.20.0 ([#174](https://github.com/Project-Colony/Eidos/issues/174)) ([78215cc](https://github.com/Project-Colony/Eidos/commit/78215ccc23d2647fdb61e5bd65647ff483719adc))
* **deps:** bump the cargo-minor group with 25 updates ([#170](https://github.com/Project-Colony/Eidos/issues/170)) ([4381968](https://github.com/Project-Colony/Eidos/commit/4381968d0927cb6c64a7f00273dacf398a0d17e1))
* **deps:** update zbus and zvariant for three security advisories ([#173](https://github.com/Project-Colony/Eidos/issues/173)) ([9c9dccc](https://github.com/Project-Colony/Eidos/commit/9c9dccc4b1860f28a51ef01c3fdc0b030207874f))

## [1.25.0](https://github.com/Project-Colony/Eidos/compare/v1.24.3...v1.25.0) (2026-12-22)


### Features

* **gui:** preview Oblivion, Fallout 3, New Vegas and Fallout 4 meshes ([#165](https://github.com/Project-Colony/Eidos/issues/165)) ([bb52bb4](https://github.com/Project-Colony/Eidos/commit/bb52bb463e493ded8aca739a8ec3d924e473e231))
* **gui:** show the texture of effect shaders in Skyrim NIF previews ([bb52bb4](https://github.com/Project-Colony/Eidos/commit/bb52bb463e493ded8aca739a8ec3d924e473e231))
* **gui:** turn, move and zoom the NIF preview with the mouse ([bb52bb4](https://github.com/Project-Colony/Eidos/commit/bb52bb463e493ded8aca739a8ec3d924e473e231))


### Fixes

* **archives:** read Oblivion BSAs that set archive flag 0x100 ([bb52bb4](https://github.com/Project-Colony/Eidos/commit/bb52bb463e493ded8aca739a8ec3d924e473e231))
* **gui:** keep a dialog open when a click lands between its buttons ([#166](https://github.com/Project-Colony/Eidos/issues/166)) ([fc12f71](https://github.com/Project-Colony/Eidos/commit/fc12f710f2c24ddb7a6430fdb3964a578bc1dd8b))
* **gui:** keep the NIF preview moving while a slider is dragged quickly ([bb52bb4](https://github.com/Project-Colony/Eidos/commit/bb52bb463e493ded8aca739a8ec3d924e473e231))
* **gui:** leave hidden objects, refraction surfaces and editor markers out of NIF previews ([bb52bb4](https://github.com/Project-Colony/Eidos/commit/bb52bb463e493ded8aca739a8ec3d924e473e231))
* **launch:** keep Oblivion's vanilla archives when the INI has no SArchiveList ([#164](https://github.com/Project-Colony/Eidos/issues/164)) ([6add8b7](https://github.com/Project-Colony/Eidos/commit/6add8b7a32e506a3ed3f8a334f4f8c69d4d2244d))

## [1.24.3](https://github.com/Project-Colony/Eidos/compare/v1.24.2...v1.24.3) (2026-12-20)


### Fixes

* **deps:** bump moxcms from 0.8.1 to 0.8.2 ([#159](https://github.com/Project-Colony/Eidos/issues/159)) ([65e53df](https://github.com/Project-Colony/Eidos/commit/65e53dfbf1bf7b3506f047b439aa987ff620a24a))
* **deps:** bump the cargo-minor group with 25 updates ([#157](https://github.com/Project-Colony/Eidos/issues/157)) ([b60c5a7](https://github.com/Project-Colony/Eidos/commit/b60c5a70f9690409cf97458ab41bc604c805c811))
* **deps:** bump windows-sys from 0.52.0 to 0.59.0 ([#158](https://github.com/Project-Colony/Eidos/issues/158)) ([8999fac](https://github.com/Project-Colony/Eidos/commit/8999facd55f3425a4898fd24579ee6593a09bf13))
* **nexus:** download files whose CDN link has spaces in the name ([#162](https://github.com/Project-Colony/Eidos/issues/162)) ([bbe731b](https://github.com/Project-Colony/Eidos/commit/bbe731bc738fa70534705d027bc5daaf5d55a97b)), closes [#161](https://github.com/Project-Colony/Eidos/issues/161)

## [1.24.2](https://github.com/Project-Colony/Eidos/compare/v1.24.1...v1.24.2) (2026-12-16)


### Fixes

* **deps:** bump the cargo-minor group with 16 updates ([#153](https://github.com/Project-Colony/Eidos/issues/153)) ([9b57273](https://github.com/Project-Colony/Eidos/commit/9b5727395c7105aadaf5133c60d609d1f9c133da))
* **deps:** bump the cargo-minor group with 8 updates ([#151](https://github.com/Project-Colony/Eidos/issues/151)) ([22a8c05](https://github.com/Project-Colony/Eidos/commit/22a8c05219dd80f8c28168abca6dc2de15d636c1))
* **gui:** stop clipping download buttons and plugin pins, and reflow narrow panes ([#154](https://github.com/Project-Colony/Eidos/issues/154)) ([dad4a18](https://github.com/Project-Colony/Eidos/commit/dad4a18b3ed6c1d2a5e609d5ac953d23a6432650))


### Documentation

* redesign the README with screenshots, a launch diagram and its 15 translations ([#155](https://github.com/Project-Colony/Eidos/issues/155)) ([51e9b4c](https://github.com/Project-Colony/Eidos/commit/51e9b4c14e33133e676b0baec699b3942f485206))

## [1.24.1](https://github.com/Project-Colony/Eidos/compare/v1.24.0...v1.24.1) (2026-11-24)


### Documentation

* bring the README, guide, internals and translations up to 1.24 ([#142](https://github.com/Project-Colony/Eidos/issues/142)) ([1156e7c](https://github.com/Project-Colony/Eidos/commit/1156e7c016835067f540445aa09d6ceeb76f3ee3))
* finish the 1.24 review follow-ups and fix a flaky plugin test ([#144](https://github.com/Project-Colony/Eidos/issues/144)) ([26094ca](https://github.com/Project-Colony/Eidos/commit/26094ca96149b5f136b0c06839d2df06205afd27))

## [1.24.0](https://github.com/Project-Colony/Eidos/compare/v1.23.0...v1.24.0) (2026-11-10)


### Features

* **collections:** browse Nexus collections, check and restore an installed collection's order, report what an update changed, and show a mod's Nexus page ([#140](https://github.com/Project-Colony/Eidos/issues/140)) ([a285c48](https://github.com/Project-Colony/Eidos/commit/a285c48a08aa9a8a4d8ef7d340d78f3e35411497))
* **health:** flag sTestFile, Starfield blueprint, patch order, extender script, Linux limit and BodySlide path problems ([#133](https://github.com/Project-Colony/Eidos/issues/133)) ([91c2f6e](https://github.com/Project-Colony/Eidos/commit/91c2f6e720ec7555aa2efd5f2ee64f9ddab693e2))
* **instance:** run an instance from a Wabbajack Stock Game or a frozen copy of the game version ([#141](https://github.com/Project-Colony/Eidos/issues/141)) ([c5f6e87](https://github.com/Project-Colony/Eidos/commit/c5f6e87f585f24c72b15eafde69372f02e16708c))
* **launch:** per-profile shortcuts through the store, direct start, eidos shell, prefix tools and desktop notifications ([#135](https://github.com/Project-Colony/Eidos/issues/135)) ([38ad34e](https://github.com/Project-Colony/Eidos/commit/38ad34ec8a9e8ab320e7dcbd9648b2f96701016c))
* **launch:** test runs that keep or throw away what the game wrote, and a bisect search that finds the mod behind a problem ([#138](https://github.com/Project-Colony/Eidos/issues/138)) ([74fa787](https://github.com/Project-Colony/Eidos/commit/74fa787bba1e2ddc4db96b1bfffcfdea719d109f))
* **mods:** richer mod filters, plugin details, tool recipes, Data tab exe actions, BethINI restore points and saves from other devices ([#137](https://github.com/Project-Colony/Eidos/issues/137)) ([2aac89c](https://github.com/Project-Colony/Eidos/commit/2aac89c98ba9a5e40868c4dd19069bacd70effd9))
* **nexus:** track and endorse on Nexus, install finished downloads on their own, and say when a newer Eidos is out ([#136](https://github.com/Project-Colony/Eidos/issues/136)) ([bd5da64](https://github.com/Project-Colony/Eidos/commit/bd5da64fa989cab002d8d0e28b79de0c2dd33853))
* **prereqs:** ship vcrun2022 and .NET runtimes with Eidos, start profiles from the game's defaults, per-profile launch wrappers, and smaller binaries ([#139](https://github.com/Project-Colony/Eidos/issues/139)) ([f6bd7c9](https://github.com/Project-Colony/Eidos/commit/f6bd7c959027a0caab390838de7776472b785aa0))

## [1.23.0](https://github.com/Project-Colony/Eidos/compare/v1.22.0...v1.23.0) (2026-11-10)


### Features

* **health:** name the cause of extender, game update, Proton and crash failures, and add eidos check ([#128](https://github.com/Project-Colony/Eidos/issues/128)) ([0490ee3](https://github.com/Project-Colony/Eidos/commit/0490ee3d1c8b5d7810ebbbd305a32198963541f4))
* **launch:** start the game through the store that owns the copy, stop a stuck run, rebuild a prefix, and import MO2 tools ([#131](https://github.com/Project-Colony/Eidos/issues/131)) ([da69a97](https://github.com/Project-Colony/Eidos/commit/da69a97b16f4c9fe7f1809dad06e85ee7862591a))
* **mods:** warn before breaking saves, undo edits, clean and light-flag plugins on copies, and journal every run ([#132](https://github.com/Project-Colony/Eidos/issues/132)) ([2928f99](https://github.com/Project-Colony/Eidos/commit/2928f99936c50ad07d465fe57fd85cd495c6ff7a))
* **nexus:** follow each mod's own domain and update chain, update in place with FOMOD replay, and help free accounts with collections ([#129](https://github.com/Project-Colony/Eidos/issues/129)) ([de0a7f4](https://github.com/Project-Colony/Eidos/commit/de0a7f42bb1007f040f7075f4df314ce13973384))

## [1.22.0](https://github.com/Project-Colony/Eidos/compare/v1.21.1...v1.22.0) (2026-11-09)


### Features

* **fuse:** tell Wine which directories fold case, and share one passthrough backing per inode ([#124](https://github.com/Project-Colony/Eidos/issues/124)) ([4744ca4](https://github.com/Project-Colony/Eidos/commit/4744ca4bf993c505e597d1d73dd86d4c32647e93))
* **gui:** filter plugins, show masters, extract archives, and copy a redacted Health report ([#126](https://github.com/Project-Colony/Eidos/issues/126)) ([6012bc6](https://github.com/Project-Colony/Eidos/commit/6012bc66182811c8e0e3299d80ff86cd3ae06415))
* **tools:** run tools on Heroic copies, per-tool env and runner, and give Synthesis the .NET 10 SDK ([#125](https://github.com/Project-Colony/Eidos/issues/125)) ([a8989aa](https://github.com/Project-Colony/Eidos/commit/a8989aa68fdffccb4d912c12f19edd2e17a87661))

## [1.21.1](https://github.com/Project-Colony/Eidos/compare/v1.21.0...v1.21.1) (2026-11-09)


### Fixes

* **gui:** keep the plugin list still on click, and give Pandora 5 the .NET 10 runtime ([#121](https://github.com/Project-Colony/Eidos/issues/121)) ([6182774](https://github.com/Project-Colony/Eidos/commit/61827747a1b2aebc66bc95f2a15216cbadd70fc5))

## [1.21.0](https://github.com/Project-Colony/Eidos/compare/v1.20.0...v1.21.0) (2026-11-07)


### Features

* **instance:** write a ModOrganizer.ini so PGPatcher and PGLite can use their Mod Organizer 2 mode ([#117](https://github.com/Project-Colony/Eidos/issues/117)) ([cce916b](https://github.com/Project-Colony/Eidos/commit/cce916bbe1a5669af4b293a63a559405ba8bb727))


### Fixes

* **instance:** register a new instance on a fresh config, and answer eidos tool --help ([#118](https://github.com/Project-Colony/Eidos/issues/118)) ([41849f8](https://github.com/Project-Colony/Eidos/commit/41849f8504e3d477a5e9fe9e44a73a81b0f243b8))


### Documentation

* **guide:** PGPatcher writes to its own Output location, not the Overwrite ([#116](https://github.com/Project-Colony/Eidos/issues/116)) ([0ffd414](https://github.com/Project-Colony/Eidos/commit/0ffd414c00f68a2c6dc35a0e49cce7daa7348f41))

## [1.20.0](https://github.com/Project-Colony/Eidos/compare/v1.19.6...v1.20.0) (2026-10-29)


### Features

* **games:** add Crimson Desert for ASI and ReShade mods ([#109](https://github.com/Project-Colony/Eidos/issues/109)) ([8116ce7](https://github.com/Project-Colony/Eidos/commit/8116ce76854cba4ac1178e4dc5d534406b63c50d))
* **transfer:** check each pack before naming it, add PAR2 recovery data, and pack level 1 in 16 MB solid blocks ([#107](https://github.com/Project-Colony/Eidos/issues/107)) ([fdf413a](https://github.com/Project-Colony/Eidos/commit/fdf413a9a8ae6b1e24e1569c19b3b00985731cdf))

## [1.19.6](https://github.com/Project-Colony/Eidos/compare/v1.19.5...v1.19.6) (2026-10-21)


### Performance

* keep the layer index alive, cut FUSE round trips, and move file walks off the GUI click path ([#105](https://github.com/Project-Colony/Eidos/issues/105)) ([6316a45](https://github.com/Project-Colony/Eidos/commit/6316a4560f62ba19b33bef44cec95d684f923c48))

## [1.19.5](https://github.com/Project-Colony/Eidos/compare/v1.19.4...v1.19.5) (2026-10-19)


### Fixes

* **gui:** offer to forget mods deleted outside Eidos and track the prerequisite install ([#103](https://github.com/Project-Colony/Eidos/issues/103)) ([df9ed2f](https://github.com/Project-Colony/Eidos/commit/df9ed2ffb92247aa709bd34f6ab3b95033617cc6))

## [1.19.4](https://github.com/Project-Colony/Eidos/compare/v1.19.3...v1.19.4) (2026-10-16)


### Fixes

* **collections:** keep collection folders recognisable after MO2 saves meta.ini or the user renames them ([#100](https://github.com/Project-Colony/Eidos/issues/100)) ([856e962](https://github.com/Project-Colony/Eidos/commit/856e9624bf55bfebbf428d2b7223738ef1ccf3ce))

## [1.19.3](https://github.com/Project-Colony/Eidos/compare/v1.19.2...v1.19.3) (2026-10-16)


### Fixes

* **release:** sync Cargo.lock with 1.19.2 and find a new release PR from release-please's output ([#98](https://github.com/Project-Colony/Eidos/issues/98)) ([02f4d5c](https://github.com/Project-Colony/Eidos/commit/02f4d5cdab64e2c907fa339c3f2f99afbcda29ef))

## [1.19.2](https://github.com/Project-Colony/Eidos/compare/v1.19.1...v1.19.2) (2026-10-14)


### Documentation

* restore the translated guides and keep them in sync with the English ([#96](https://github.com/Project-Colony/Eidos/issues/96)) ([5337a0c](https://github.com/Project-Colony/Eidos/commit/5337a0c2917102e910cb708b404efb64d7898f0a))

## [1.19.1](https://github.com/Project-Colony/Eidos/compare/v1.19.0...v1.19.1) (2026-10-14)


### Fixes

* bundle the DirectX DLLs in eidos again and deploy them automatically ([#94](https://github.com/Project-Colony/Eidos/issues/94)) ([e2dffde](https://github.com/Project-Colony/Eidos/commit/e2dffde5ae9b38080a735a6861f5df34b700c131))

## [1.19.0](https://github.com/Project-Colony/Eidos/compare/v1.18.4...v1.19.0) (2026-10-14)


### Features

* adopt the Colony design system with shared themes, fonts, text scaling, Preferences navigation and a French interface ([#89](https://github.com/Project-Colony/Eidos/issues/89)) ([3939d65](https://github.com/Project-Colony/Eidos/commit/3939d6537328abd4a63e7e1b14e1a7cde4ba5d46))
* answer --version and run the eidos CLI from the eidos-gui binary ([f3ab736](https://github.com/Project-Colony/Eidos/commit/f3ab7369c4e04ef7d644962047841e58fd03d839))
* ship eidos-linux, a single signed file Colony installs, plus eidos-linux-bundle.tar.gz replacing the versioned tarball and its .sha256 ([f3ab736](https://github.com/Project-Colony/Eidos/commit/f3ab7369c4e04ef7d644962047841e58fd03d839))


### Fixes

* open Preferences from the first-run screens and keep a broken preferences file instead of overwriting it ([#92](https://github.com/Project-Colony/Eidos/issues/92)) ([a1477f2](https://github.com/Project-Colony/Eidos/commit/a1477f2c85b67c3f3fda97ea0762b0786542f2d5))
* **paths:** migrate data safely into the Colony layout and keep legacy files as fallback ([#76](https://github.com/Project-Colony/Eidos/issues/76)) ([acbc0f2](https://github.com/Project-Colony/Eidos/commit/acbc0f2c61a8d2e6507a90318540d89bb72afc0b))
* **paths:** never move an instance under a running Eidos, and clean up after a crashed move ([#78](https://github.com/Project-Colony/Eidos/issues/78)) ([4552027](https://github.com/Project-Colony/Eidos/commit/4552027ac4273c8a00cc34529da11c5e275fdf91))
* stop shipping Microsoft DirectX DLLs inside eidos and install them through winetricks when a mod or tool needs them ([#87](https://github.com/Project-Colony/Eidos/issues/87)) ([cf01336](https://github.com/Project-Colony/Eidos/commit/cf01336783a5fa21b495e9690903b64c7102c896))


### Documentation

* remove agent artefacts and translated copies and bring the docs up to date ([#86](https://github.com/Project-Colony/Eidos/issues/86)) ([97cca9b](https://github.com/Project-Colony/Eidos/commit/97cca9bd1dd0e938bbf505f5ba85d647dbdbd697))

## [1.18.4](https://github.com/Project-Colony/Eidos/compare/v1.18.3...v1.18.4) (2026-10-08)


### Fixes

* data-integrity and responsiveness fixes from the 1.18.2 audit ([#72](https://github.com/Project-Colony/Eidos/issues/72)) ([14a497f](https://github.com/Project-Colony/Eidos/commit/14a497fa69249e5b605b38ae4b50adddca54cf7b))

## [1.18.3](https://github.com/Project-Colony/Eidos/compare/v1.18.2...v1.18.3) (2026-10-08)


### Fixes

* **deps:** update rustls to 0.23.45 (RUSTSEC-2026-0285) ([#73](https://github.com/Project-Colony/Eidos/issues/73)) ([1002b8a](https://github.com/Project-Colony/Eidos/commit/1002b8a03daaddb329592209796be38135858ee1))

## [1.18.2](https://github.com/Project-Colony/Eidos/compare/v1.18.1...v1.18.2) (2026-09-14)


### Fixes

* **transfer:** isolate scratch directories across concurrent backups ([#70](https://github.com/Project-Colony/Eidos/issues/70)) ([221aeb8](https://github.com/Project-Colony/Eidos/commit/221aeb86d0c80850dd7e907886fac2b4656a2e7a))

## [1.18.1](https://github.com/Project-Colony/Eidos/compare/v1.18.0...v1.18.1) (2026-09-14)


### Fixes

* **nif:** prevent container index overflow and restore automated releases ([a8e75ae](https://github.com/Project-Colony/Eidos/commit/a8e75ae1706d3abf8a57d08cd0955ea3aabf7f3f))
* **nif:** prevent index overflow when erasing large containers ([e7d2f63](https://github.com/Project-Colony/Eidos/commit/e7d2f63a3e6c430ca4f72ba4357f620175f19f7a))

## [1.18.0](https://github.com/Project-Colony/Eidos/compare/v1.17.1...v1.18.0) (2026-09-13)

### Features

* Browse, preview and export validated BSA/BA2 members from the selected physical provider; search and page large member lists.
* Preview DDS mipmaps, layers, faces and channels, and static LE/SSE NIF models with current-provider textures, orbit, zoom and wireframe.
* Install OMOD containers, supported OBMM scripts and three fixed native handlers; review choices and profile effects, preserve receipts and retry pending effects.
* Run trusted custom installers, previews and save-info extensions through checked protocols, with recorded CLI/GUI/collection choices.
* Retain backups when replacing or merging mods; apply collection bundle, file-selection, patch and exclusion recipes with verified download/runtime identity.
* Support timestamp ordering for Morrowind, Oblivion, Fallout 3 and New Vegas, Enderal SE sorting, Heroic/Legendary installations, and named-folder Stardew/7 Days to Die mods.

### Fixes

* Keep unrelated filesystem activity from restarting directory scans; avoid timestamp-projection overhead for games that do not use it.
* Preserve Root Overwrite whiteouts, opaque-directory recovery and profile-specific timestamp receipts; avoid indexing Data twice during Root setup.
* Keep preview work off the GUI event loop and reject stale installation, profile, file-picker and preview results.
* Bind scripted installation receipts to the archive actually decoded; reserve host metadata and hold publication locks across ordinary installers.
* Route Morrowind saves, 7 Days to Die user mods and prerequisite DLLs through the selected installation and prefix.
* Include the native NIF helper and upstream notices in packages; refresh all affected translations.

### Compatibility

* NIF previews are static and approximate. OMOD support is finite; arbitrary C#/VB scripts are not executed. Trusted extensions have the user's filesystem access.
* External stores require an explicit compatible launch command; external Tier-2 runtime installation remains manual. Flatpak/AppImage packaging is unverified.
* Verification evidence and remaining limits are recorded in [the follow-up ledger](https://github.com/Project-Colony/Eidos/blob/v1.18.0/docs/project/mo2-followups/progress.md). No Skyrim/Proton gameplay or FPS improvement is claimed.

## [1.17.1](https://github.com/Project-Colony/Eidos/compare/v1.16.0...v1.17.1) (2026-09-12)

### Fixes

* Prepare FUSE and user namespaces consistently in CI and release builds, so the isolated root/Overwrite launch test runs on Ubuntu. The 1.17.0 candidate was not published.

## [1.17.0](https://github.com/Project-Colony/Eidos/compare/v1.16.0...v1.17.0) (2026-09-12) — unpublished candidate

### Features

* Inspect Bethesda archive-member conflicts with winning archive, plugin and mod origins.
* Diagnose plugin headers, index capacity and declared SKSE/runtime compatibility before launch.
* Recover collection installations with durable folder reservations and exact Nexus file identity.
* Record tool inputs and generated Overwrite outputs, and show observed input drift.

### Fixes

* Stage new and replacement installations before publication; preserve existing files and report incomplete merges.
* Protect union renames, directory-cache invalidation, save rescue and root/Overwrite loader selection.
* Validate download resumes, backup boundaries, destination links and case-insensitive collisions.
* Preserve concurrent metadata edits and reject stale GUI results; share checked Nexus updates between CLI and GUI.
* Report profile, manifest and INI write failures; correct Unicode parsing, runtime locking and LOOT case bridging.
* Install without elevated privileges by default and reuse one installer for release packages.

### Verification

* Reviewed all 22 workspace crates; 1,336 distinct Cargo tests, 24 mounted FUSE checks and one isolated root/Overwrite launch check passed locally.
* Release build, production Clippy and translation/link checks passed with Rust 1.94.1.
* No Skyrim/Proton gameplay validation was performed for this release. Static DLL checks cannot certify hook behavior.


## [1.16.0](https://github.com/Project-Colony/Eidos/compare/v1.15.0...v1.16.0) (2026-09-07)


### Features

* **collections:** install a Nexus collection the way its author built it ([554ccd4](https://github.com/Project-Colony/Eidos/commit/554ccd4f8b55e618d9012c4c022b4e335335f988))

## [1.15.0](https://github.com/Project-Colony/Eidos/compare/v1.14.3...v1.15.0) (2026-09-07)


### Features

* **tools:** seed the argument a known tool cannot run without ([#62](https://github.com/Project-Colony/Eidos/issues/62)) ([76f64d9](https://github.com/Project-Colony/Eidos/commit/76f64d9d947082ed3e8f1f2e4bee021f9bf8e680))
* **transfer:** pack a whole instance into one .eidos file, and put it back ([#59](https://github.com/Project-Colony/Eidos/issues/59)) ([3b1429a](https://github.com/Project-Colony/Eidos/commit/3b1429a39d4f7d055e85f4ef6464eb7b35241be0))


### Fixes

* **gui:** stop flagging Steam's own S: drive and a launcher path that resolves ([#57](https://github.com/Project-Colony/Eidos/issues/57)) ([7aa51e5](https://github.com/Project-Colony/Eidos/commit/7aa51e563151129a3fd2748fafa2d6f718fa4693))
* **nexus:** follow Nexus's key rotation instead of carrying one in the binary ([#60](https://github.com/Project-Colony/Eidos/issues/60)) ([3944577](https://github.com/Project-Colony/Eidos/commit/39445779984b35e30179e8b2a7c8931987167140))

## [1.14.3](https://github.com/Project-Colony/Eidos/compare/v1.14.2...v1.14.3) (2026-09-03)


### Fixes

* **build:** put the workspace versions back in Cargo.lock ([#55](https://github.com/Project-Colony/Eidos/issues/55)) ([fc44728](https://github.com/Project-Colony/Eidos/commit/fc44728cea3ab950a2767f40b81268dfa5ed3c58))

## [1.14.2](https://github.com/Project-Colony/Eidos/compare/v1.14.1...v1.14.2) (2026-09-03)


### Fixes

* **gamefeatures:** report the plugin that actually failed ([#53](https://github.com/Project-Colony/Eidos/issues/53)) ([332681e](https://github.com/Project-Colony/Eidos/commit/332681e4a06668eab3e417de5d995373b38833e1))
* three causes of a flaky test suite, none of them the tests ([#52](https://github.com/Project-Colony/Eidos/issues/52)) ([729cf6a](https://github.com/Project-Colony/Eidos/commit/729cf6ab7317ce29615d6e83206f70d49961864e))

## [1.14.1](https://github.com/Project-Colony/Eidos/compare/v1.14.0...v1.14.1) (2026-09-03)


### Performance

* **build:** one codegen unit, for a 22% smaller binary ([#50](https://github.com/Project-Colony/Eidos/issues/50)) ([ebe43a1](https://github.com/Project-Colony/Eidos/commit/ebe43a15df30f2f74bebf291c165d7c0234596ff))

## [1.14.0](https://github.com/Project-Colony/Eidos/compare/v1.13.0...v1.14.0) (2026-09-03)


### Features

* **install:** extract on a worker thread, with a progress dialog ([#48](https://github.com/Project-Colony/Eidos/issues/48)) ([4c2c7b0](https://github.com/Project-Colony/Eidos/commit/4c2c7b066c7076a551d22bdba14352b01b021dc9))

## [1.13.0](https://github.com/Project-Colony/Eidos/compare/v1.12.0...v1.13.0) (2026-09-02)


### Features

* **gamefeatures:** warn when the prefix's C++ runtime is split ([#46](https://github.com/Project-Colony/Eidos/issues/46)) ([c0d726e](https://github.com/Project-Colony/Eidos/commit/c0d726ed73f30d006254252540ec912d0d3cdbd8))


### Fixes

* **nexus:** keep the OAuth secrets out of Debug output ([#45](https://github.com/Project-Colony/Eidos/issues/45)) ([54cad22](https://github.com/Project-Colony/Eidos/commit/54cad229d1c8c19228d9dfff848384e1c09857f3))

## [1.12.0](https://github.com/Project-Colony/Eidos/compare/v1.11.2...v1.12.0) (2026-08-26)


### Features

* **gui:** animation, Preferences to the Colony convention, and the 57 shared palettes ([#41](https://github.com/Project-Colony/Eidos/issues/41)) ([7f71b25](https://github.com/Project-Colony/Eidos/commit/7f71b2545b470040ecc11cffbb9df8ebedeec86f))
* **gui:** drag the divider to resize the two panes ([#40](https://github.com/Project-Colony/Eidos/issues/40)) ([97c68e5](https://github.com/Project-Colony/Eidos/commit/97c68e566931f2d624f7f194b125a1241e19ebf4))

## [1.11.2](https://github.com/Project-Colony/Eidos/compare/v1.11.1...v1.11.2) (2026-08-25)


### Internals

* **docs:** one directory per language, mirroring the repo root ([#38](https://github.com/Project-Colony/Eidos/issues/38)) ([bfa2998](https://github.com/Project-Colony/Eidos/commit/bfa299862b1e9dbcb3124edfb374e1e141081eea))

## [1.11.1](https://github.com/Project-Colony/Eidos/compare/v1.11.0...v1.11.1) (2026-08-25)


### Fixes

* **instance:** the lock table and the kernel could disagree, and it failed a release ([#36](https://github.com/Project-Colony/Eidos/issues/36)) ([63735b4](https://github.com/Project-Colony/Eidos/commit/63735b4a4b39f979b919fdd76a1f7d934dfc73bd))

## [1.11.0](https://github.com/Project-Colony/Eidos/compare/v1.10.0...v1.11.0) (2026-08-25)


### Features

* **docs:** translate the player-facing pages, and make a stale one impossible to ignore ([#34](https://github.com/Project-Colony/Eidos/issues/34)) ([1fa2a06](https://github.com/Project-Colony/Eidos/commit/1fa2a0640a09ae8c3b77108a9e31c6cad7329a45))


### Fixes

* **gamedef:** let a user game declare its own tools, and correct two stale accounts ([#33](https://github.com/Project-Colony/Eidos/issues/33)) ([65ab4bd](https://github.com/Project-Colony/Eidos/commit/65ab4bdb223ed9aa84a69049cc7455dff3595f42))

## [1.10.0](https://github.com/Project-Colony/Eidos/compare/v1.9.1...v1.10.0) (2026-08-25)


### Features

* **gui:** watch Eidos's own machinery, not only the user's mods ([#29](https://github.com/Project-Colony/Eidos/issues/29)) ([3a5a0bf](https://github.com/Project-Colony/Eidos/commit/3a5a0bf4c69c29adab7547fc9eaa456d76b38868))


### Fixes

* **gui:** main was red on the pinned toolchain, on a lint the newer one drops ([#32](https://github.com/Project-Colony/Eidos/issues/32)) ([55bd10a](https://github.com/Project-Colony/Eidos/commit/55bd10a99a84ebaf624c9fba80822348fe11f824))
* **install:** an archive that used Windows path separators installed as a flat pile ([#28](https://github.com/Project-Colony/Eidos/issues/28)) ([a34f4c9](https://github.com/Project-Colony/Eidos/commit/a34f4c9d7da9c1b4183597f4821088c146d76217))
* **proton:** the prefix's S: drive belongs on the library root, not on steamapps ([#30](https://github.com/Project-Colony/Eidos/issues/30)) ([bd9f897](https://github.com/Project-Colony/Eidos/commit/bd9f8975f732c9fc4af963a6b5d05341030ea20f))

## [1.9.1](https://github.com/Project-Colony/Eidos/compare/v1.9.0...v1.9.1) (2026-08-25)


### Fixes

* **tools:** a tool started from the GUI got neither its profile nor a usable game path ([#26](https://github.com/Project-Colony/Eidos/issues/26)) ([115f065](https://github.com/Project-Colony/Eidos/commit/115f0657e19c717f5d19a5a687795f7697c92b61))

## [1.9.0](https://github.com/Project-Colony/Eidos/compare/v1.8.2...v1.9.0) (2026-08-24)


### Features

* **tools:** find xEdit and its QuickAutoClean twin instead of waiting to be told ([0752772](https://github.com/Project-Colony/Eidos/commit/075277234a467411e3c1c6392c0333377934aa16))

## [1.8.2](https://github.com/Project-Colony/Eidos/compare/v1.8.1...v1.8.2) (2026-08-24)


### Fixes

* **gui:** renaming a mod sent it to the top of the list, disabled ([0368347](https://github.com/Project-Colony/Eidos/commit/03683478f1e0c9bb1e4c3d82353ff41c76613551))
* **loot:** the sort never used record overlap, so a dragged plugin stayed put ([c5fb1fe](https://github.com/Project-Colony/Eidos/commit/c5fb1fe9e256f492bb0676dcfaa3ca6aaaf80035))
* **nexus:** a stored sign-in was rejected on every launch, by an endpoint that cannot accept it ([1a6012d](https://github.com/Project-Colony/Eidos/commit/1a6012d98a8bb36ce17ce4651d028500e784b66e))

## [1.8.1](https://github.com/Project-Colony/Eidos/compare/v1.8.0...v1.8.1) (2026-08-24)


### Documentation

* the eleven parity features, collections, and where files live now ([98988e8](https://github.com/Project-Colony/Eidos/commit/98988e8d95a554e28b5f28b67a974cb34191f75d))

## [1.8.0](https://github.com/Project-Colony/Eidos/compare/v1.7.1...v1.8.0) (2026-08-24)


### Features

* **addons:** user extensions, as manifests rather than loaded code ([7eb28c1](https://github.com/Project-Colony/Eidos/commit/7eb28c17b7d3b8867372b473c8011b65e34f5872))
* **downloads:** pause, resume and cancel a transfer ([890cc8c](https://github.com/Project-Colony/Eidos/commit/890cc8c844118e0cc9514b2dea7be44490fce98a))
* **gui:** a File menu listing every folder that matters ([b313631](https://github.com/Project-Colony/Eidos/commit/b313631eca9f5918c16155ef3ba00275c6840be8))
* **gui:** a log pane, reading the files that actually hold the answers ([89c6baa](https://github.com/Project-Colony/Eidos/commit/89c6baa309b49a951aee49ecf7bc5b4814977dd8))
* **gui:** a page link for mods that are not on Nexus ([09ef093](https://github.com/Project-Colony/Eidos/commit/09ef093b00ea34f08f39b7064962daccb13e4458))
* **gui:** an Archives tab that says why each BSA/BA2 does or does not load ([d15190b](https://github.com/Project-Colony/Eidos/commit/d15190bb5cf2f9be81934f0b6b6eb9248e8cfd97))
* **gui:** an INI editor, on the copy that actually persists ([eb43ed2](https://github.com/Project-Colony/Eidos/commit/eb43ed218508f59b35d76168e02c8b7b9ba896d6))
* **gui:** an instance manager, and a fix for every atomic write in the tree ([788565c](https://github.com/Project-Colony/Eidos/commit/788565cd5801d92c39cd29952159b6d289f8c054))
* **gui:** back a mod up before touching it, and restore it after ([a3f0361](https://github.com/Project-Colony/Eidos/commit/a3f03619bba81454379ebdc48942776fe9210119))
* **gui:** backups, a plugin context menu, and MD5 recovery for stray archives ([19e1235](https://github.com/Project-Colony/Eidos/commit/19e12357a77620edbae1229ec32a34b8e44b6264))
* **gui:** collapse others, hover-to-expand, and the four mouse-keyboard gestures ([71dceb9](https://github.com/Project-Colony/Eidos/commit/71dceb961a8239a88999f477c6a43ed563ba0fdc))
* **gui:** colour any mod, and surface its note on the row ([7964deb](https://github.com/Project-Colony/Eidos/commit/7964deb882830799c9da89e547317815b8340252))
* **gui:** editable categories, and six filter fixes ([d4d2650](https://github.com/Project-Colony/Eidos/commit/d4d26504329b4008a896b50896417c1d1af95c8f))
* **gui:** eight optional columns, and sorting by any of them ([23a9ac2](https://github.com/Project-Colony/Eidos/commit/23a9ac23b138013c619bfb765f9e7679ffe7c36b))
* **gui:** export the mod list from the window, with scope and columns ([f4afbed](https://github.com/Project-Colony/Eidos/commit/f4afbed46ff1346dc8a38ee8269fab9132721fe6))
* **gui:** filter the mod list by state, not just by name ([ba6a640](https://github.com/Project-Colony/Eidos/commit/ba6a6408a2ca939fe9a1463dd54b343040b87092))
* **gui:** group the list by category or by source ([010a344](https://github.com/Project-Colony/Eidos/commit/010a34465e4b1472bea3943a6657a1cec62fe83f))
* **gui:** highlight the plugins the selected mod ships ([320b7c6](https://github.com/Project-Colony/Eidos/commit/320b7c6607daa3c4f8a97b45c703047c46e79af2))
* **gui:** install and create at a chosen position, and bulk enable/disable ([7dc1181](https://github.com/Project-Colony/Eidos/commit/7dc11815e84fde06d9c0d1df0c8ef32bb929c65a))
* **gui:** install by dragging, from the Downloads list and from the desktop ([9d39d01](https://github.com/Project-Colony/Eidos/commit/9d39d0162a9a0662e0ef30084490ed15c9ea6e9f))
* **gui:** make the Data tab read the real union, and give it depth ([09c4504](https://github.com/Project-Colony/Eidos/commit/09c45046ed97839fe4667758210ef71688a6f02a))
* **gui:** new folder, rename, delete and open in a mod's file tree ([bfe5538](https://github.com/Project-Colony/Eidos/commit/bfe5538da527f06b276d15015121c64c7688f633))
* **gui:** preview images and text from the Data tab and a mod's file tree ([ca0d1df](https://github.com/Project-Colony/Eidos/commit/ca0d1df8bf498155898c4924fb75ccce3cf39cb3))
* **gui:** save screenshots, multi-select, transfer between profiles, and a watcher ([e784081](https://github.com/Project-Colony/Eidos/commit/e78408102c16555ce79e754fa6a5dbac8e3eb326))
* **gui:** send Overwrite files back to the mods that provide them ([e85633e](https://github.com/Project-Colony/Eidos/commit/e85633ec64e4f0e10757917fc5e227d9e01dfe88))
* **gui:** send plugins to an exact index, and show what is left of the Nexus budget ([0d7a28d](https://github.com/Project-Colony/Eidos/commit/0d7a28d06115cfe5121633d417311ba946e3e81d))
* **gui:** show that a drop will be taken, and say when it cannot be ([9282051](https://github.com/Project-Colony/Eidos/commit/928205103c35413b2181dd82a51ddeb2c3cfba93))
* **gui:** the Downloads tab as an archive library, not a transfer queue ([d842f32](https://github.com/Project-Colony/Eidos/commit/d842f321df99a08fbdb6a861c302a8ec139a26cc))
* **gui:** the two state flags, and MO2's own key for silencing them ([a1cac39](https://github.com/Project-Colony/Eidos/commit/a1cac3917db468b5d9a85cb6e77099450bc8098b))
* **nexus:** collections, as a browser rather than an installer ([c9ba2c0](https://github.com/Project-Colony/Eidos/commit/c9ba2c025b74a39a0e517c73c2a15923059ecd4d))
* **nexus:** flag mods whose Nexus page has been taken down ([f33a6e8](https://github.com/Project-Colony/Eidos/commit/f33a6e80721cc29741cbc1cfed1f1321642542e8))
* **nexus:** offline mode, and a CDN order that is an order not a filter ([837de00](https://github.com/Project-Colony/Eidos/commit/837de008b62490475557e33144eec69a67a62705))
* **nexus:** record who made a mod, and link to their profile ([0d775e0](https://github.com/Project-Colony/Eidos/commit/0d775e0e3e06ff4f11207abae867fa1291e95d73))
* **paths:** the Colony layout, and stop the tests eating your preferences ([eefd0eb](https://github.com/Project-Colony/Eidos/commit/eefd0eb1929a8bcd27417ffd4cb763360ecd4dbc))
* **tools:** capture a tool's output into a mod instead of the Overwrite ([160a399](https://github.com/Project-Colony/Eidos/commit/160a3993e5cbb4a63be09128cff6d26809fb9f26))
* **tools:** Steam AppID, hide, pin, and a desktop shortcut ([2852f8b](https://github.com/Project-Colony/Eidos/commit/2852f8b04b067c39b7b10a14b69834a56fa38ca4))


### Fixes

* 35 defects found reviewing the eight new features ([e260224](https://github.com/Project-Colony/Eidos/commit/e260224e36079e90f040bb7b5c87d1a771fdc8d2))
* 41 defects found reviewing the fourteen features ([7468d84](https://github.com/Project-Colony/Eidos/commit/7468d84a7356901a99e094c8d5ab654c49ed9eac))
* **cli:** a download link is not a log rotation bucket ([888c5d1](https://github.com/Project-Colony/Eidos/commit/888c5d1fa536e246a51cca6fee3ac935ee89acdc))
* **gui:** a confirmation carries a name, not a position in a list ([40f78f8](https://github.com/Project-Colony/Eidos/commit/40f78f8a6947dd89e920100bce49208a7aa04037))
* **gui:** one answer to "which rows is the list drawing", and everything asks it ([9048519](https://github.com/Project-Colony/Eidos/commit/9048519dda91cfe7ce7c71ac6a46b71eaf1a72a0))
* **gui:** the collection pane's fetch button was an unmetered installer ([dfce933](https://github.com/Project-Colony/Eidos/commit/dfce9330d92cd6b0b8db2d09206b02546ec843ef))
* **log:** bound the log directory, and stop the sweep eating the wrong files ([90d9bd3](https://github.com/Project-Colony/Eidos/commit/90d9bd36d758f809cd428b655fda5446ee42c6d3))
* **nexus:** a mod knows who made it from the moment it lands ([c01beb5](https://github.com/Project-Colony/Eidos/commit/c01beb54712fdb4cb233e771fb8179b5f70282ff))
* the second review pass, including two defects in the first pass's fix ([05ac149](https://github.com/Project-Colony/Eidos/commit/05ac14912473302ef97260465f5b05001bc582a0))


### Performance

* **gui:** stop reading the filesystem on every frame ([61766f0](https://github.com/Project-Colony/Eidos/commit/61766f09f775805da8978e033476b49847908cdd))


### Documentation

* cover output capture, drag-install, download controls, and the new panes ([b2be006](https://github.com/Project-Colony/Eidos/commit/b2be0068c4e28126fb0110fce05c1bada04844ff))
* **meta:** set_uploader keeps the name when the URL is unusable ([0a683d4](https://github.com/Project-Colony/Eidos/commit/0a683d4a3e9b91471e56fd2ca382f0facd573316))

## [1.7.1](https://github.com/Project-Colony/Eidos/compare/v1.7.0...v1.7.1) (2026-08-22)


### Fixes

* **nexus:** read the account from the token, not from users/validate ([fad3c1f](https://github.com/Project-Colony/Eidos/commit/fad3c1fb3c0edb1a6a5fda87717b2bd9429b7f93))

## [1.7.0](https://github.com/Project-Colony/Eidos/compare/v1.6.0...v1.7.0) (2026-08-22)


### Features

* **nexus:** sign in under Eidos's own registered client id ([df494cd](https://github.com/Project-Colony/Eidos/commit/df494cdf5dd0de78db834a9964575a8cbb86b3f3))

## [1.6.0](https://github.com/Project-Colony/Eidos/compare/v1.5.0...v1.6.0) (2026-08-20)


### Features

* read Fallout 4 saves, and stop shifting every save's timestamp ([0d473fa](https://github.com/Project-Colony/Eidos/commit/0d473fa990ac633bfa06b00d7f6ce23da93b8844))

## [1.5.0](https://github.com/Project-Colony/Eidos/compare/v1.4.1...v1.5.0) (2026-08-18)


### Features

* portable instances are first-class - registry, CLI paths, GUI reopen ([3ebf75e](https://github.com/Project-Colony/Eidos/commit/3ebf75e592db2137c0ed44f3e6d4e96b2011b184))
* refuse an instance inside a game's install folder ([9f88404](https://github.com/Project-Colony/Eidos/commit/9f884049be8696d3a0e4db3652decc98f3afbe00))

## [1.4.1](https://github.com/Project-Colony/Eidos/compare/v1.4.0...v1.4.1) (2026-08-17)


### Documentation

* a Steam launch options section in the README ([cd6d35a](https://github.com/Project-Colony/Eidos/commit/cd6d35abf9bd63f0db3774e92c12df5bae80bed3))
* Community Shaders DLSS and frame generation under Eidos ([61f414b](https://github.com/Project-Colony/Eidos/commit/61f414ba276ab06ca2019bab30a389db6f039a62))
* name the final launch command for a CS/DLSS setup outright ([5aacaa1](https://github.com/Project-Colony/Eidos/commit/5aacaa1beb5f3ed29c3a40c9013a65a1ef6a6799))

## [1.4.0](https://github.com/Project-Colony/Eidos/compare/v1.3.0...v1.4.0) (2026-08-17)


### Features

* **nexus:** remove personal API keys, sign in with OAuth only ([#7](https://github.com/Project-Colony/Eidos/issues/7)) ([cdd3219](https://github.com/Project-Colony/Eidos/commit/cdd321990e0bf9a81b5f4d846905125b42dc942b))


### Fixes

* correctness defects, a read-shape survey, and every dependency up to date ([#15](https://github.com/Project-Colony/Eidos/issues/15)) ([725d6d4](https://github.com/Project-Colony/Eidos/commit/725d6d4ed74639c0d6ef15757cb4deffb56d060b))
* **gui:** eleven verified defects from a full read of the remaining GUI, and LOOT plugin flags ([46abd31](https://github.com/Project-Colony/Eidos/commit/46abd317185cbfeafdf871d9283da81251b72311))
* thirteen defects found by a crate-by-crate sweep of all seventeen crates ([a4778c2](https://github.com/Project-Colony/Eidos/commit/a4778c2f4995e9acb4c638e3fc86d883e0c45d52))

## [1.3.0](https://github.com/Project-Colony/Eidos/compare/v1.2.0...v1.3.0) (2026-08-04)


### Features

* **gui:** MO2 parity for conflicts, dragging, and a Colony-shaped Settings ([#8](https://github.com/Project-Colony/Eidos/issues/8)) ([9aad5f7](https://github.com/Project-Colony/Eidos/commit/9aad5f749c31f9105923d41bd1c6f257f6056660))


### Performance

* **core:** index the overwrite, taking directory ops out of resolution ([#13](https://github.com/Project-Colony/Eidos/issues/13)) ([8ce6821](https://github.com/Project-Colony/Eidos/commit/8ce68211e23932798ca70022d6a089f64912011b))


### Internals

* **cli:** one module per subcommand ([#10](https://github.com/Project-Colony/Eidos/issues/10)) ([1a65d2f](https://github.com/Project-Colony/Eidos/commit/1a65d2f4f707dac7063c9b61a9f7959da89f777c))
* **fuse:** split the daemon into modules by role ([#9](https://github.com/Project-Colony/Eidos/issues/9)) ([484b894](https://github.com/Project-Colony/Eidos/commit/484b894669c1e51e8b7e46e8f51653e744deb846))
* **install:** make install.rs a directory module ([#11](https://github.com/Project-Colony/Eidos/issues/11)) ([808f36e](https://github.com/Project-Colony/Eidos/commit/808f36e4dda6c29e8af136e9ba6fc124068e9ec2))
* **instance:** make profile.rs a directory module, split by method ([#12](https://github.com/Project-Colony/Eidos/issues/12)) ([730311d](https://github.com/Project-Colony/Eidos/commit/730311db961f2878ed2740104d8d99f96a3029ed))

## [1.2.0](https://github.com/Project-Colony/Eidos/compare/v1.1.0...v1.2.0) (2026-08-03)


### Features

* support non-Bethesda games, starting with Stellar Blade ([#5](https://github.com/Project-Colony/Eidos/issues/5)) ([4e50858](https://github.com/Project-Colony/Eidos/commit/4e50858d5a05342889936f1e56e5b3758f2f4276))

## [1.1.0](https://github.com/Project-Colony/Eidos/compare/v1.0.2...v1.1.0) (2026-08-01)


### Features

* **gui:** let the game's own content be ordered like any other row ([9f35576](https://github.com/Project-Colony/Eidos/commit/9f3557646584c90eaa0ecf554fd36aaf6d9dcd06))


### Fixes

* **ci:** let the release job start the build it asks for ([604a0cd](https://github.com/Project-Colony/Eidos/commit/604a0cd33505cc799f0b36afd91f5977c3622c54))
* **gui:** separators could not be reordered at all ([0a4ff4b](https://github.com/Project-Colony/Eidos/commit/0a4ff4b10def21e03de85b2ec673bad6cf9b0d4e))

## [1.0.2](https://github.com/Project-Colony/Eidos/compare/v1.0.1...v1.0.2) (2026-07-31)


### Fixes

* **ci:** attach artifacts to a release that already exists ([9caf1f1](https://github.com/Project-Colony/Eidos/commit/9caf1f18c2e97415fd4a615271cc078b74180498))
* **ci:** stop naming a component this repo does not have ([12ea5a2](https://github.com/Project-Colony/Eidos/commit/12ea5a2983c3676978bd24c8012b2ca72065d3ae))

## [1.0.1](https://github.com/Project-Colony/Eidos/compare/v1.0.0...v1.0.1) (2026-07-31)


### Fixes

* **ci:** release-please cannot read a version the crates inherit ([bc28968](https://github.com/Project-Colony/Eidos/commit/bc2896844c124192ef35ac334f79fe9b2d983cc1))
* **ci:** stop assuming a Cargo package lives at the workspace root ([18a3acb](https://github.com/Project-Colony/Eidos/commit/18a3acbd26df16c2ce3d272caff2a13ea118612c))
* **ci:** sync Cargo.lock on a condition that actually holds ([b94cd90](https://github.com/Project-Colony/Eidos/commit/b94cd909ac571f68bd8aeb8ce58251b20d1b1a1b))
* **ci:** tag the version line so release-please can find it ([a4531f1](https://github.com/Project-Colony/Eidos/commit/a4531f11f5850526b77e7b55b29884d9fe14008e))
* **ci:** use the command that actually rewrites Cargo.lock ([86705be](https://github.com/Project-Colony/Eidos/commit/86705be8a63040703004379d965a93aaefb9ac9f))

## 1.0.0

Skyrim SE has been played through Eidos daily for weeks - SKSE, script-extender
preloaders, Creation Club, LOOT-sorted load orders, per-profile saves, tools
generating LOD and bodies into the Overwrite. Nothing in the design is
provisional any more, so the version stops pretending it is.

### Correctness

Every one of these failed *silently*. That is what made them worth the release.

* **A mod spelling one directory two ways lost everything under the second.**
  ext4 keeps `meshes/` and `Meshes/` apart; the merged view must not, and real
  mods ship both. The resolver committed to the exact-case match for a component
  and abandoned the whole layer when the rest of the path was not underneath it.
  On a real 50-layer instance that hid 74 files of one mod, with no error
  anywhere ([#e606a65]).
* **The game path in the Wine prefix stopped being re-registered** once anything
  else overwrote it. The game's own 32-bit launcher rewrites that key through
  whatever drive letter Wine offers, and Steam then moves the letter - leaving a
  value that was correct when written and resolved to nothing afterwards. Tools
  died citing a directory that does not exist and naming neither Eidos nor the
  cause.
* **xEdit's QuickAutoClean ran without the compatibility mode** the rest of the
  family gets. It is the executable users actually run, since cleaning the
  official masters is a prerequisite of DynDOLOD and most load-order guides.
* **Clearing the Overwrite or turning it into a mod took no instance lock**, so
  it could run against an instance another process was using.

### DynDOLOD, end to end

DynDOLOD's LOD generator is routed to Wine's Mono, whose `System.Uri` initialiser
calls a method Mono does not implement: it dies before its first line of work and
leaves a log holding a version banner and nothing else. Installing .NET Framework
does not help, because Proton replaces the loader that would find it on every
prefix update.

Eidos now provisions the modern .NET runtime that build needs, as a third tier of
prerequisite - fetched once, checksum-verified against a value compiled into the
binary, and shared by every instance.

### Nexus

* OAuth: the client authenticates with an access token wherever it accepted an
  API key, choosing between them from what is stored and renewing a stale
  session. Signing in still waits on a `client_id` from Nexus; everything under
  it is here and tested.
* The account tier is always spelled out. "(Premium)" or nothing made a free
  account indistinguishable from one whose tier had not been checked - and the
  difference decides whether a download link can be fetched at all.

### Speed

A save that took twenty seconds to load takes six to seven, and cell changes are
immediate.

| | before | now |
|---|---|---|
| directory reads in one session | 5,608,084 | 464,564 |
| `opendir` | 516,301 | 1 |
| `readdir` | 799 ms | 105 ms |

Measured on a real instance played normally. `index_health`, `index_agrees` and
`listing_cost` reproduce every figure on your own setup, and `index_agrees` is
what caught the case-folding bug above.

### Interface

* The LOOT report no longer closes when you click it, and copies whole to the
  clipboard - it is a worklist you read off while xEdit runs on another screen.
* Each tool prerequisite shows its real state, and the missing ones are buttons.
* The window has a desktop identity, so it has an icon in your taskbar.
* Eidos has a mark: a fragmented E resolving into a lozenge - the layers becoming
  one view, and *eidos*, the Form.

### Documentation

Reorganised by who is reading: `guide/` to use it, `internals/` to read the code,
`project/` for why it exists. The README is a front page again.

---

Earlier releases: [0.5.1](https://github.com/Project-Colony/Eidos/releases/tag/v0.5.1),
[0.5.0](https://github.com/Project-Colony/Eidos/releases/tag/v0.5.0).

[#e606a65]: https://github.com/Project-Colony/Eidos/commit/e606a65
