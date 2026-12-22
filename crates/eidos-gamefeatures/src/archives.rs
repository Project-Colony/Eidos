//! Game-specific archive activation, separate from directory parsing and mod layers.
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveActivation {
    pub name: String,
    pub plugin: Option<String>,
    pub order_uncertain: bool,
}
#[derive(Debug, Clone, Default)]
pub struct ArchivePlan {
    /// Lowest precedence first. For ambiguous groups consult `diagnostics`.
    pub archives: Vec<ArchiveActivation>,
    pub diagnostics: Vec<String>,
}

/// Test association using libloot's per-game rules. `plugin` must be enabled.
/// Starfield's voice suffix uses the selected INI language (e.g. `en`, `fr`).
pub fn archive_matches_plugin(game_id: &str, archive: &str, plugin: &str, language: &str) -> bool {
    let a = archive.to_ascii_lowercase();
    let p = plugin.to_ascii_lowercase();
    let Some((stem, ext)) = p.rsplit_once('.') else {
        return false;
    };
    if stem.is_empty() || !matches!(ext, "esp" | "esm" | "esl") || a.contains(['/', '\\']) {
        return false;
    }
    match game_id {
        "skyrim" => a == format!("{stem}.bsa"),
        "skyrimse" | "skyrimvr" | "enderalse" => {
            a == format!("{stem}.bsa") || a == format!("{stem} - textures.bsa")
        }
        "oblivion" | "oblivionremastered" => {
            ext == "esp" && a.ends_with(".bsa") && a.starts_with(stem)
        }
        "fallout3" | "falloutnv" => a.ends_with(".bsa") && a.starts_with(stem),
        "fallout4" | "fallout4vr" => a.ends_with(".ba2") && a.starts_with(stem),
        "starfield" => [
            " - main".to_string(),
            " - textures".into(),
            " - localization".into(),
            format!(" - voices_{}", language.to_ascii_lowercase()),
        ]
        .iter()
        .any(|suffix| a == format!("{stem}{suffix}.ba2")),
        _ => false,
    }
}

/// Inputs are winning Data-root archive names, enabled plugins in load order,
/// and INI texts in increasing override priority. A later INI replaces a key;
/// lists are never unioned with superseded values. Missing named archives and
/// uncertain engine ordering are explicit diagnostics, not silent omissions.
pub fn archive_plan(
    game_id: &str,
    available: &[String],
    active_plugins: &[String],
    ini_texts: &[String],
    language: &str,
) -> ArchivePlan {
    let mut plan = ArchivePlan::default();
    if !matches!(
        game_id,
        "morrowind"
            | "oblivion"
            | "oblivionremastered"
            | "fallout3"
            | "falloutnv"
            | "skyrim"
            | "skyrimse"
            | "enderalse"
            | "skyrimvr"
            | "fallout4"
            | "fallout4vr"
            | "starfield"
    ) {
        plan.diagnostics
            .push(format!("Archive activation is unsupported for {game_id}."));
        return plan;
    }
    let available: BTreeMap<_, _> = available
        .iter()
        .filter(|n| !n.contains(['/', '\\']))
        .map(|n| (n.to_ascii_lowercase(), n.clone()))
        .collect();
    let mut ini = BTreeMap::new();
    for text in ini_texts {
        let mut document = BTreeMap::new();
        let mut section = String::new();
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with([';', '#']) {
                continue;
            }
            // The shared header rule, so a BOM'd first section is not read as
            // keys of section "" (the engine sees past the BOM).
            if let Some(s) = eidos_ini::section_header(line) {
                section = s.to_ascii_lowercase();
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                document
                    .entry((section.clone(), k.trim().to_ascii_lowercase()))
                    .or_insert_with(|| v.trim().to_string());
            }
        }
        ini.extend(document);
    }
    let language = ini
        .get(&("general".into(), "slanguage".into()))
        .map(String::as_str)
        .unwrap_or(language);
    let language = if language.is_empty() { "en" } else { language };
    let keys: &[&str] = match game_id {
        "morrowind" => &[],
        "oblivion" | "oblivionremastered" | "fallout3" | "falloutnv" => &["sarchivelist"],
        "skyrim" | "skyrimse" | "skyrimvr" | "enderalse" => {
            &["sresourcearchivelist", "sresourcearchivelist2"]
        }
        _ => &[
            "sresourcearchivelist",
            "sresourcearchivelist2",
            "sresourcearchivelistbeta",
            "sresourceindexfilelist",
            "sresourcearchive2list",
            "sresourcestartuparchivelist",
            "sresourcearchivememorycachelist",
            "sresourceenglishvoicelist",
        ],
    };
    let mut registered = Vec::new();
    if game_id == "morrowind" {
        let mut numbered: Vec<_> = ini
            .iter()
            .filter_map(|((section, key), value)| {
                (section == "archives")
                    .then(|| {
                        key.strip_prefix("archive ")
                            .and_then(|i| i.parse::<u32>().ok())
                            .map(|i| (i, value))
                    })
                    .flatten()
            })
            .collect();
        numbered.sort_by_key(|(i, _)| *i);
        if available.contains_key("morrowind.bsa") {
            registered.push("Morrowind.bsa".into());
        }
        for (expected, (actual, value)) in numbered.into_iter().enumerate() {
            if actual != expected as u32 {
                plan.diagnostics.push(format!("Morrowind archive numbering stops at missing Archive {expected}; later entries are not active."));
                break;
            }
            registered.push(value.clone());
        }
    } else {
        for key in keys {
            let mut value = ini.get(&("archive".into(), (*key).into())).cloned();
            // The list the next launch writes (see `enable_bsa_invalidation`),
            // which is the engine default when the INI names no vanilla archive.
            if game_id == "oblivion" {
                value = eidos_gamedef::oblivion_archive_list(value.as_deref()).or(value);
            }
            if let Some(value) = value {
                registered.extend(
                    value
                        .split(',')
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_string),
                );
            }
        }
    }
    let mut seen = BTreeSet::new();
    for name in registered {
        if !seen.insert(name.to_ascii_lowercase()) {
            continue;
        }
        let resolved = available.get(&name.to_ascii_lowercase());
        if resolved.is_none() {
            plan.diagnostics.push(format!(
                "INI-registered archive {name} is missing from the active layers."
            ));
        }
        plan.archives.push(ArchiveActivation {
            name: resolved.cloned().unwrap_or(name),
            plugin: None,
            order_uncertain: false,
        });
    }
    for plugin in active_plugins {
        // Every rule in `archive_matches_plugin` needs the archive name to start
        // with the plugin's stem, so only the keys from the stem onward can
        // match, and the map is sorted by that same lowercase name. Testing each
        // plugin against every archive was P x A calls with four allocations
        // each, run on the UI thread after every mod or plugin toggle (16 ms
        // for 236 plugins and 300 archives). The rule stays the filter; the
        // range only skips names it would reject, in the same order.
        let lower = plugin.to_ascii_lowercase();
        let stem = lower.rsplit_once('.').map_or("", |(stem, _)| stem);
        let mut matched: Vec<_> = available
            .range::<str, _>((Bound::Included(stem), Bound::Unbounded))
            .take_while(|(key, _)| key.starts_with(stem))
            .map(|(_, name)| name)
            .filter(|name| archive_matches_plugin(game_id, name, plugin, language))
            .cloned()
            .collect();
        // Skyrim SE and Starfield have explicit suffix sequences. Arbitrary-suffix
        // engines have no proven same-plugin tie order in the upstream readers.
        if matches!(game_id, "skyrimse" | "skyrimvr" | "enderalse" | "starfield") {
            matched.sort_by_key(|name| {
                let n = name.to_ascii_lowercase();
                if n.ends_with(" - textures.bsa") {
                    1
                } else if n.ends_with(" - main.ba2") {
                    0
                } else if n.ends_with(" - textures.ba2") {
                    1
                } else if n.ends_with(" - localization.ba2") {
                    2
                } else if n.contains(" - voices_") {
                    3
                } else {
                    0
                }
            });
        }
        if matched.len() > 1
            && matches!(
                game_id,
                "oblivion"
                    | "oblivionremastered"
                    | "fallout3"
                    | "falloutnv"
                    | "fallout4"
                    | "fallout4vr"
            )
        {
            plan.diagnostics.push(format!("Archive order within {plugin} is unverified; alphabetical display order is provisional: {}.",matched.join(", ")));
        }
        for name in matched {
            if seen.insert(name.to_ascii_lowercase()) {
                plan.archives.push(ArchiveActivation {
                    name,
                    plugin: Some(plugin.clone()),
                    order_uncertain: matches!(
                        game_id,
                        "oblivion"
                            | "oblivionremastered"
                            | "fallout3"
                            | "falloutnv"
                            | "fallout4"
                            | "fallout4vr"
                    ),
                });
            }
        }
    }
    if matches!(
        game_id,
        "morrowind" | "oblivion" | "oblivionremastered" | "fallout3" | "falloutnv"
    ) && !plan.archives.is_empty()
    {
        plan.diagnostics.push("Legacy archive/loose precedence also depends on timestamps and archive invalidation; displayed load-order precedence assumes invalidation is enabled.".into());
    }
    plan
}

pub fn orphan_archives_for_game(
    game_id: &str,
    archives: &[(String, String)],
    active_plugins: &[String],
    ini_archives: &[String],
    language: &str,
) -> Vec<(String, String)> {
    archives
        .iter()
        .filter(|(_, a)| {
            !ini_archives.iter().any(|i| i.eq_ignore_ascii_case(a))
                && !active_plugins
                    .iter()
                    .any(|p| archive_matches_plugin(game_id, a, p, language))
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn names(s: &[&str]) -> Vec<String> {
        s.iter().map(|s| s.to_string()).collect()
    }
    #[test]
    fn game_rules_do_not_treat_sse_as_arbitrary_prefix() {
        for (game, a, p, want) in [
            ("skyrimse", "Foo - Scripts.bsa", "Foo.esp", false),
            ("skyrimse", "FOO - TEXTURES.BSA", "foo.esm", true),
            ("skyrim", "Foo - Textures.bsa", "Foo.esp", false),
            ("oblivion", "FooMore.bsa", "Foo.esm", false),
            ("oblivion", "FooMore.bsa", "Foo.esp", true),
            ("falloutnv", "FooMore.bsa", "Foo.esm", true),
            ("fallout4", "FooMore.ba2", "Foo.esl", true),
            ("morrowind", "Foo.bsa", "Foo.esp", false),
            ("starfield", "Foo - Voices_fr.ba2", "Foo.esm", true),
        ] {
            assert_eq!(
                archive_matches_plugin(game, a, p, "fr"),
                want,
                "{game}: {a}"
            )
        }
    }
    #[test]
    fn enderal_uses_sse_archive_rules_and_its_effective_ini() {
        let plan = archive_plan(
            "enderalse",
            &names(&[
                "Base.bsa",
                "Patch.bsa",
                "Patch - Textures.bsa",
                "Patch - Scripts.bsa",
            ]),
            &names(&["Patch.esp"]),
            &names(&["[Archive]\nsResourceArchiveList=Base.bsa\n"]),
            "en",
        );
        assert!(plan.diagnostics.is_empty(), "{:?}", plan.diagnostics);
        assert_eq!(
            plan.archives
                .iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>(),
            ["Base.bsa", "Patch.bsa", "Patch - Textures.bsa"]
        );
        assert_eq!(plan.archives[1].plugin.as_deref(), Some("Patch.esp"));
    }

    #[test]
    fn an_oblivion_list_without_vanilla_archives_plans_the_default() {
        // Oblivion_default.ini names the vanilla archives only in SMaster* keys,
        // which Oblivion.exe does not read, so a profile seeded from it has no
        // SArchiveList and the engine loads its built-in list. Eidos plans the
        // list its next launch writes.
        let vanilla = [
            "Oblivion - Meshes.bsa",
            "Oblivion - Textures - Compressed.bsa",
            "Oblivion - Sounds.bsa",
            "Oblivion - Voices1.bsa",
            "Oblivion - Voices2.bsa",
            "Oblivion - Misc.bsa",
        ];
        let mut files = names(&vanilla);
        files.push("Oblivion - Invalidation.bsa".into());
        files.push("Foo.bsa".into());
        let listed = |ini: &str| {
            archive_plan(
                "oblivion",
                &files,
                &names(&["Oblivion.esm"]),
                &names(&[ini]),
                "en",
            )
            .archives
            .into_iter()
            .map(|a| a.name)
            .collect::<Vec<_>>()
        };
        let seeded =
            "[Archive]\r\nSMasterMeshesArchiveFileName=Oblivion - Meshes.bsa\r\nbUseArchives=1\r\n";
        assert_eq!(listed(seeded), vanilla);
        assert_eq!(listed("[Archive]\nSArchiveList=\n"), vanilla);
        // Earlier Eidos versions wrote the invalidation dummy, and archives OMOD
        // scripts registered, over a missing list; the default goes back in.
        let mut repaired = vec!["Oblivion - Invalidation.bsa"];
        repaired.extend(vanilla);
        assert_eq!(
            listed("[Archive]\nSArchiveList=Oblivion - Invalidation.bsa\n"),
            repaired
        );
        repaired.push("Foo.bsa");
        assert_eq!(
            listed("[Archive]\nSArchiveList=Oblivion - Invalidation.bsa, Foo.bsa\n"),
            repaired
        );
        // A list that names a vanilla archive is the engine's list as written.
        assert_eq!(
            listed("[Archive]\nSArchiveList=Oblivion - Meshes.bsa\n"),
            ["Oblivion - Meshes.bsa"]
        );
        // Fallout 3 and New Vegas ship the list in their default INI: no fallback.
        let plan = archive_plan(
            "fallout3",
            &names(&["Fallout - Meshes.bsa"]),
            &[],
            &names(&["[Archive]\n"]),
            "en",
        );
        assert!(plan.archives.is_empty());
    }

    #[test]
    fn a_bom_does_not_hide_the_first_ini_section() {
        // A StarfieldCustom.ini saved as "UTF-8 with BOM": its first section is
        // still [Archive] to the engine, so the archive it lists is registered.
        let plan = archive_plan(
            "starfield",
            &names(&["MyMod - Main.ba2"]),
            &[],
            &names(&["\u{feff}[Archive]\r\nsResourceArchiveList2=MyMod - Main.ba2\r\n"]),
            "en",
        );
        assert_eq!(
            plan.archives
                .iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>(),
            ["MyMod - Main.ba2"],
            "{:?}",
            plan.diagnostics
        );
    }

    #[test]
    fn disabled_archives_ini_overrides_language_and_order() {
        let files = names(&[
            "Base.bsa",
            "Removed.bsa",
            "A.bsa",
            "A - Textures.bsa",
            "B.bsa",
            "Disabled.bsa",
            "A - Scripts.bsa",
        ]);
        let plan = archive_plan(
            "skyrimse",
            &files,
            &names(&["A.esp", "B.esm"]),
            &names(&[
                "[Archive]\nsResourceArchiveList=Removed.bsa\n",
                "[Archive]\nsResourceArchiveList=Base.bsa\n",
            ]),
            "en",
        );
        assert_eq!(
            plan.archives
                .iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>(),
            ["Base.bsa", "A.bsa", "A - Textures.bsa", "B.bsa"]
        );
        assert!(plan.diagnostics.is_empty());
        assert_eq!(plan.archives[1].plugin.as_deref(), Some("A.esp"));
        let plan = archive_plan(
            "starfield",
            &names(&["A - Voices_en.ba2", "A - Voices_fr.ba2"]),
            &names(&["A.esm"]),
            &names(&["[General]\nsLanguage=fr\n"]),
            "en",
        );
        assert_eq!(plan.archives[0].name, "A - Voices_fr.ba2");
        assert_eq!(plan.archives.len(), 1);
    }
    #[test]
    fn a_stem_that_prefixes_another_plugin_keeps_each_rules_matches() {
        let files = names(&[
            "Fo.bsa",
            "FooBar.bsa",
            "Foo - Textures.bsa",
            "Fop.bsa",
            "Foo.bsa",
        ]);
        let plugins = names(&["Foo.esp", "FooBar.esp", "NoExtension"]);
        let plan = |game| {
            archive_plan(game, &files, &plugins, &[], "en")
                .archives
                .into_iter()
                .map(|a| (a.name, a.plugin.unwrap_or_default()))
                .collect::<Vec<_>>()
        };
        let pair = |a: &str, p: &str| (a.to_string(), p.to_string());
        // Exact names: FooBar.bsa belongs to FooBar.esp, not to Foo.esp.
        assert_eq!(
            plan("skyrimse"),
            [
                pair("Foo.bsa", "Foo.esp"),
                pair("Foo - Textures.bsa", "Foo.esp"),
                pair("FooBar.bsa", "FooBar.esp"),
            ]
        );
        // Prefix rule: Foo.esp claims every name it prefixes, FooBar.bsa
        // included, and nothing outside the "foo" range.
        assert_eq!(
            plan("fallout3"),
            [
                pair("Foo - Textures.bsa", "Foo.esp"),
                pair("Foo.bsa", "Foo.esp"),
                pair("FooBar.bsa", "Foo.esp"),
            ]
        );
    }
    #[test]
    fn morrowind_ini_numbering_missing_and_unsupported_are_explicit() {
        let plan = archive_plan(
            "morrowind",
            &names(&["A.bsa", "B.bsa"]),
            &[],
            &names(&["[Archives]\nArchive 1=B.bsa\nArchive 0=A.bsa\nArchive 2=Missing.bsa"]),
            "en",
        );
        assert_eq!(
            plan.archives
                .iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>(),
            ["A.bsa", "B.bsa", "Missing.bsa"]
        );
        assert_eq!(plan.diagnostics.len(), 2);
        assert!(!archive_plan("unknown", &[], &[], &[], "en")
            .diagnostics
            .is_empty());
    }
}
