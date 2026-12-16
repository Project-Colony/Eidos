<!-- eidos-i18n: source=README.md sha=38e5a9b2ca920843d915c64d86cd6b89d8719221 -->

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/brand/png/eidos-logo-1024.png">
  <img src="../../../assets/brand/png/eidos-logo-light-1024.png" alt="Logo d'Eidos : un E aux barres brisées à côté d'un losange creux" width="280">
</picture>

# Eidos

Un gestionnaire de mods natif pour Linux qui
fonctionne comme Mod Organizer 2 et n'écrit jamais dans le dossier de votre jeu.

[![Latest release](https://img.shields.io/github/v/release/Project-Colony/Eidos?label=release&color=801f2c)](https://github.com/Project-Colony/Eidos/releases/latest)
[![CI](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-801f2c)](../../../LICENSE)
[![Platform: Linux](https://img.shields.io/badge/platform-linux-801f2c)](#installation)
[![Colony app: system](https://img.shields.io/badge/Colony-system-801f2c)](https://github.com/Project-Colony/Colony)

[Installation](#installation) | [Options de lancement Steam](#options-de-lancement-steam) | [Jeux pris en charge](#jeux-pris-en-charge) | [Documentation](docs/README.md) | [Traductions](#traductions) | [Confidentialité](#confidentialité) | [Versions](https://github.com/Project-Colony/Eidos/releases)

</div>

> 🇬🇧 L'anglais fait foi. En cas de désaccord entre cette page et
> [README.md](../../../README.md), c'est l'anglais qui a raison.

Sous Linux, Mod Organizer 2 tourne sous Wine. Limo écrit des liens dans le
dossier du jeu, et Fluorine-Manager monte une vue de vos mods que tous les
programmes du système peuvent voir. Eidos est un programme natif qui construit
une vue fusionnée de vos mods à chaque lancement : un montage FUSE dans un
espace de noms de montage que seuls les processus du jeu voient. Rien n'est
copié dans le dossier du jeu, donc un plantage ne laisse rien à nettoyer. Eidos
a des définitions de jeu pour Skyrim, Fallout, Oblivion, Morrowind, Starfield et
Enderal, ainsi que pour Stellar Blade, Stardew Valley, 7 Days to Die et Crimson
Desert.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/screenshots/main-window.png">
  <img src="../../../assets/screenshots/main-window-light.png" alt="La fenêtre principale d'Eidos sur une instance Skyrim Special Edition. À gauche : la liste des mods par ordre de priorité, regroupés sous des séparateurs colorés nommés Essentials, User Interface et Gameplay, avec la ligne Overwrite en bas. À droite : l'onglet Plugins avec l'ordre de chargement, l'index de mod de chaque plugin et un bouton Trier avec LOOT." width="100%">
</picture>

> [!NOTE]
> L'auteur joue tous les jours à Skyrim SE avec Eidos, avec SKSE, des
> préchargeurs de script extender, Creation Club, des ordres de chargement triés
> par LOOT et des sauvegardes par profil. C'est la seule famille de jeux
> éprouvée en jeu réel à ce jour. Dix autres jeux Bethesda et quatre autres jeux
> sont câblés et attendent des testeurs (voir
> [Jeux pris en charge](#jeux-pris-en-charge)). Les résultats sur ces jeux vont
> dans le [suivi des tickets](https://github.com/Project-Colony/Eidos/issues).

## Pourquoi Eidos

- La vue fusionnée vit dans un espace de noms de montage privé que seul l'arbre
  de processus du jeu peut voir. Les autres programmes, un second jeu compris,
  voient le vrai dossier du jeu. Quand le jeu se termine ou est tué, ou que la
  machine perd le courant, l'espace de noms disparaît avec ses processus.
- Chaque profil a ses propres `modlist.txt`, `plugins.txt`, `loadorder.txt`,
  INI et sauvegardes, au-dessus d'un seul dossier `mods/` que tous les profils
  partagent. Au lancement, les fichiers de plugins et le dossier de sauvegardes
  du profil sont montés par liaison sur les chemins du jeu, si bien que changer
  de profil change à la fois l'ordre de chargement et les sauvegardes.
- Eidos n'installe ni assistant setuid ni démon système, et n'a besoin ni de
  `sudo setcap` ni d'une modification de `/etc/fuse.conf`. Le démon FUSE tourne
  sous votre utilisateur pour un seul lancement et se termine avec le jeu.
- Avant chaque exécution, Eidos garde un instantané de l'ordre de chargement. Si
  un plantage abîme `plugins.txt`, l'onglet Diagnostics le compare à
  l'instantané, et *Restaurer l'ordre d'avant la session* remet l'ancien ordre.
  Si le jeu laisse un `plugins.txt` où tous les plugins sont désactivés, Eidos
  garde l'ordre de chargement du profil et montre pourquoi.
- *Partie test* démarre le jeu avec les mods du profil, sans mods, ou avec
  seulement les mods activés sélectionnés et leurs masters. Les sauvegardes, les
  changements d'INI, l'état des plugins, la sortie de l'Overwrite et les
  journaux de cette exécution vont dans `<instance>/test-run/`, et vous gardez
  ou jetez chaque groupe quand le jeu se termine. Les écritures faites ailleurs,
  par exemple dans le registre de Wine, ne sont pas redirigées
  ([Parties test](docs/guide/usage.md#parties-test)).
- Eidos indexe les couches en lecture seule une fois au montage, donc trouver
  un fichier est une seule recherche par hachage au lieu d'une vérification dans
  chaque dossier de mod. Sur une vraie instance Skyrim SE jouée normalement, le
  chargement d'une sauvegarde est passé d'environ 20 secondes à 6 ou 7, et les
  lectures de dossiers d'une session de 5,6 millions à 335 mille
  ([internals/performance.md](../../../docs/internals/performance.md), en anglais).

### Comment il se compare

| | Eidos | MO2 via Wine | Fluorine-Manager | Limo / déployeurs par liens |
|---|---|---|---|---|
| Gestionnaire natif | oui | non, une appli Windows dans Wine | oui (portage Qt) | oui |
| Dossier du jeu intact | oui, toujours | oui | oui | non, des liens y sont écrits |
| Vue fusionnée visible par | le jeu seul | le jeu seul | tout le système | sans objet |
| Nettoyage après plantage | aucun | aucun | récupération de montage mort | dé-déploiement manuel |
| Mods root (ENB, préchargeurs) | oui, nativement | greffon requis | greffon requis | partiel |
| Privilèges requis | aucun | aucun | modifier `/etc/fuse.conf` | aucun |

[project/landscape.md](../../../docs/project/landscape.md) (en anglais) a un
tableau plus long qui couvre chaque approche sous Linux.

## Fonctionne comme Mod Organizer 2

La fenêtre principale reprend la disposition en deux volets de MO2. La liste des
mods, à gauche, suit l'ordre de priorité : un mod plus bas dans la liste gagne
ses conflits de fichiers face aux mods au-dessus de lui. La ligne Overwrite, tout
en bas, gagne face à tous. Elle contient les fichiers que le jeu et vos outils
écrivent à travers la vue fusionnée. Le volet de droite a l'onglet Plugins avec
l'ordre de chargement, et les onglets Data, Conflits, Overwrite, Archives,
Sauvegardes, Téléchargements et Diagnostics. Les profils, les séparateurs, les
catégories et l'assistant du premier lancement fonctionnent comme dans MO2.

Eidos lit et écrit les fichiers de MO2, donc une configuration MO2 se reprend :

- Une liste Wabbajack installée avec CLF3 ou Jackify, ou une autre instance
  MO2, s'ouvre comme une instance portable d'Eidos. Eidos lit son dossier
  `mods/`, chaque `profiles/<name>/modlist.txt` et les listes de plugins, et
  garde son `ModOrganizer.ini`.
- Eidos modifie le `meta.ini` d'un mod sur place et garde octet pour octet
  chaque clé qu'il ne change pas, si bien que la version, l'identifiant Nexus,
  la catégorie et l'approbation venus de MO2 reviennent inchangés.
- Un fichier masqué reçoit le suffixe `.mohidden` de MO2, le catalogue des
  catégories est celui de MO2 (`categories.dat` et `nexuscatmap.dat`), et chaque
  téléchargement Nexus reçoit à côté de lui un fichier `.meta` au format MO2.
- *Importer depuis MO2*, dans le menu du profil, reprend l'ordre des mods et
  l'ordre de chargement d'un profil MO2 (`eidos import <game> <mo2-profile>`
  dans un terminal). *Importer depuis ModOrganizer.ini*, dans la fenêtre
  Exécutables, ajoute les outils d'une liste Wabbajack ou d'une instance MO2
  (`eidos tool <game> import-mo2 --write`). `eidos export` écrit le format CSV
  de MO2.

## Un lancement, étape par étape

```mermaid
flowchart TB
    accTitle: Comment se déroule un lancement par Eidos
    accDescr: La boutique démarre eidos-gui, qui lance eidos play. eidos play crée un espace de noms de montage privé qui contient une union FUSE de l'Overwrite, des mods et du dossier Data du jeu, placée au chemin Data du jeu. Le jeu lit la vue fusionnée et ses écritures atterrissent dans l'Overwrite. Les autres programmes ne voient que le vrai dossier du jeu, qui n'est jamais modifié.

    STORE["Steam, Heroic ou Legendary<br/>eidos-gui %command% ou wrapper"]
    GUI["eidos-gui<br/>la fenêtre, ne monte rien"]
    CLI["eidos play<br/>monte, lance le jeu, démonte"]

    subgraph NS["Espace de noms de montage privé, un par lancement"]
        subgraph STACK["Union Data, couche la plus haute en premier"]
            OW["Overwrite<br/>la couche en écriture"]
            MODS["Mods activés<br/>par priorité, le plus haut gagne"]
            BASE["Data du jeu<br/>couche la plus basse"]
        end
        VIEW["Vue fusionnée<br/>FUSE, au chemin Data du jeu"]
        GAME["Proton et le jeu"]
    end

    DISK[("Dossier du jeu sur le disque<br/>jamais modifié")]
    OTHER["Autres programmes<br/>gestionnaire de fichiers, outils de sauvegarde, un second jeu"]

    STORE --> GUI
    GUI -->|Lancer| CLI
    CLI -->|crée| NS
    OW ~~~ MODS ~~~ BASE
    STACK --> VIEW
    VIEW -->|fournie à| GAME
    GAME -.->|fichiers nouveaux et modifiés| OW
    DISK -.->|montage par liaison| BASE
    OTHER -->|ne voient que| DISK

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

Les cases bordeaux sont des parties d'Eidos. L'Overwrite, à la bordure cuivrée,
est la seule couche en écriture.

1. La boutique démarre `eidos-gui` avec la commande du jeu : Steam par l'option
   de lancement du jeu, Heroic ou Legendary par Eidos réglé comme wrapper du
   jeu. Rien n'est encore monté.
2. *Lancer* démarre `eidos play`, qui crée un espace de noms de montage privé.
3. À l'intérieur, `eidos play` monte par liaison le vrai dossier Data du jeu
   dans l'instance comme couche la plus basse, et monte la vue fusionnée au
   chemin Data du jeu : les mods activés au-dessus du dossier Data dans l'ordre
   de priorité, et l'Overwrite en haut comme seule couche en écriture.
4. Les sauvegardes et les fichiers de plugins du profil sont montés par liaison
   sur les chemins du jeu. Une seconde union couvre la racine du jeu quand des
   mods root en ont besoin.
5. Proton et le jeu démarrent dans l'espace de noms, avec la commande que la
   boutique a passée. Eidos ne démarre jamais le jeu lui-même avec Proton. Quand
   le jeu se termine, l'espace de noms et ses montages disparaissent avec lui.

[internals/architecture.md](../../../docs/internals/architecture.md) (en anglais)
explique la conception et pourquoi elle repose sur FUSE.

## Ce qu'il fait

<table>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/conflicts-pane.png" width="100%" alt="Onglet Conflits : les sept mods en conflit avec le nombre de leurs fichiers disputés que chacun gagne, puis les huit fichiers de texture disputés du mod sélectionné, Skyrim 202X, chacun marqué gagné ou perdu face à Cathedral Landscapes ou Majestic Mountains, et un conflit de membre d'archive avec son gagnant"><br><sub>Conflits : chaque fichier disputé et le mod qui le gagne</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/executables-dialog.png" width="100%" alt="La fenêtre Exécutables avec DynDOLOD sélectionné : son chemin, ses prérequis avec trois DLL fournies avec Eidos et .NET 10 introuvable, Capturer la sortie dans laissé sur l'Overwrite, et les boutons Épingler en haut, Masquer du sélecteur et Raccourci de bureau"><br><sub>Exécutables : les prérequis d'un outil et où va sa sortie</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/data-pane.png" width="100%" alt="Onglet Data : le dossier Data fusionné sous forme d'arbre, avec le mod ou l'Overwrite qui fournit chaque dossier et fichier, et des boutons Localiser, Voir et Masquer sur chaque ligne"><br><sub>Data : la vue fusionnée en arbre, et le mod d'où vient chaque fichier</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/diagnostics-pane.png" width="100%" alt="Onglet Diagnostics sans aucun problème trouvé : des cartes pour les fichiers du jeu avec un bouton Figer cette version, la taille de la fenêtre, le passthrough FUSE, neuf plugins dont les limites d'enregistrements n'ont pas pu être vérifiées, les masters, les fichiers générés laissés dans l'Overwrite, la version de Proton avec un bouton Reconstruire le préfixe, une archive qu'aucun plugin ne charge, et les huit plugins du script extender qui se sont chargés"><br><sub>Diagnostics : ce qui est vérifié avant et après une exécution</sub></td>
  </tr>
  <tr>
    <td colspan="2" valign="top"><img src="../../../assets/screenshots/fomod-installer-top.jpg" width="100%" alt="Un installateur FOMOD à l'étape 1 sur 2 : un choix de textures 1K, 2K ou 4K, deux extras optionnels, une image d'aperçu de l'option sélectionnée et sa description"><br><sub>Un installateur FOMOD, avec l'image et la description de l'option</sub></td>
  </tr>
</table>

### Mods et plugins

- Eidos installe les archives simples, les assistants FOMOD, les paquets BAIN
  de Wrye Bash, les conteneurs OMOD dont les scripts OBMM sont pris en charge,
  et tout le reste par un sélecteur manuel. Réinstaller ou mettre à jour un mod
  FOMOD ouvre l'assistant avec les réponses de sa dernière installation.
- Les mods root (préchargeurs de script extender, ENB, Engine Fixes)
  fonctionnent sans greffon Root Builder.
- L'ordre de chargement a le tri LOOT intégré, les index de mods tels que le
  jeu les calcule, les avertissements de masters manquants, et vos DLC et
  contenus Creation Club affichés comme des lignes non gérées. Les plugins que
  LOOT signale comme sales sont nettoyés par QuickAutoClean de xEdit dans un mod
  `Cleaned plugins`, jamais sur place.
- Ctrl+Z et Ctrl+Maj+Z annulent et rétablissent les changements de la liste des
  mods et de l'ordre de chargement. Pour les sauvegardes de Skyrim et
  Fallout 4, désactiver ou supprimer un mod qu'utilise l'une des trois
  sauvegardes les plus récentes du profil demande d'abord confirmation et nomme
  les plugins.

Les colonnes, les filtres et les gestes de souris de la liste des mods sont
décrits dans [usage.md](docs/guide/usage.md#la-liste-de-mods), et chaque onglet
de la fenêtre sous [Les onglets](docs/guide/usage.md#les-onglets).

### Instances et profils

- Une instance est globale, rangée sous `~/.local/share/Colony/Eidos/instances/`,
  ou portable : un dossier autonome que vous placez où vous voulez et que vous
  pouvez déplacer, comme les instances portables de MO2. La fenêtre, le
  lancement Steam et chaque commande de la CLI utilisent celle dont vous vous
  êtes servi en dernier, et chaque commande accepte le dossier d'une instance à
  la place d'un identifiant de jeu
  ([usage.md](docs/guide/usage.md#instances--globale-et-portable)).
- Les sauvegardes appartiennent au profil. Pour les sauvegardes de Skyrim et
  Fallout 4, Eidos compare chaque sauvegarde à vos plugins actuels et propose un
  bouton qui active ce dont elle a besoin. Après chaque session, les sauvegardes
  les plus récentes sont recopiées dans le préfixe pour Steam Cloud.
- Une instance peut lancer le jeu depuis une copie de son dossier : la copie
  propre à une liste Wabbajack, ou celle que crée *Figer cette version*, si bien
  qu'une mise à jour de la boutique ne change pas les fichiers que le jeu
  exécute
  ([usage.md](docs/guide/usage.md#fichiers-du-jeu--linstallation-de-la-boutique-ou-une-copie)).
- Un profil peut porter des variables de lancement et des wrappers pour les
  exécutions de son jeu et de ses outils, et le bouton *Sauvegardes* de la barre
  d'outils garde des points de restauration de sa liste de mods, de son ordre de
  chargement et de ses INI. `eidos sessions` liste les exécutions enregistrées
  et compare l'une d'elles à l'état actuel.
- Eidos 1.18.4 et les versions plus anciennes rangeaient leurs fichiers dans
  `~/.config/eidos/`, `~/.local/share/eidos/` et `~/.local/state/`. Le premier
  lancement d'une version plus récente les transfère vers les dossiers Colony
  listés sous [Confidentialité](#confidentialité)
  ([internals/paths.md](../../../docs/internals/paths.md#moving-off-the-old-layout), en anglais).

### Nexus

- Se connecter à Nexus, dans votre navigateur, permet à Eidos de recevoir les
  liens Mod Manager Download du site, de vérifier les mises à jour et d'afficher
  les auteurs. `eidos nxm --register`, que `install.sh` lance pour vous, fait
  d'Eidos le gestionnaire `nxm://`.
- Une mise à jour suit la chaîne de successeurs que l'auteur a définie sur Nexus
  et remplace le dossier du mod par le nouveau fichier, avec une sauvegarde de
  l'ancien proposée. Le mod garde sa priorité et son état activé, et les
  réponses FOMOD enregistrées à l'installation sont rejouées.
- Les collections s'installent à partir de leurs recettes, avec une progression
  reprenable et un rapport des étapes qu'Eidos ne prend pas en charge. Avec un
  compte gratuit, Eidos ouvre tour à tour la page Nexus de chaque fichier requis
  manquant, et vous appuyez sur le bouton de téléchargement de la page
  ([usage.md](docs/guide/usage.md#installer-une-collection-nexus)).
- Le *Mode hors ligne* (Préférences, Nexus) arrête l'accès à Nexus et la
  vérification quotidienne de version.

### Outils

- xEdit, BodySlide, DynDOLOD et d'autres outils de modding s'exécutent à travers
  la vue fusionnée dans le préfixe Wine du jeu (le préfixe Proton de Steam, ou
  celui qu'Heroic a créé). Ce qu'ils écrivent atterrit dans l'Overwrite, et
  *Créer un mod...* le déplace dans un nouveau mod.
- Pour Skyrim SE, Eidos trouve SSEEdit, SSEEdit QuickAutoClean, PGPatcher,
  Pandora, Nemesis, FNIS, BodySlide, DynDOLOD, TexGen, xLODGen, Synthesis et
  BethINI Pie dans le dossier du jeu, dans un mod, ou dans le dossier d'outils
  que vous gardez à côté de vos jeux, chacun avec les runtimes dont il a besoin.
  Les autres jeux ont leur propre liste.
- Rien n'est téléchargé tant que vous n'installez pas les prérequis d'un outil.
  Le paquet de version fournit les installateurs de Visual C++ 2015-2022 et du
  .NET 8 Desktop Runtime de Microsoft, ainsi que le runtime .NET 10. Sans le
  paquet, Eidos télécharge les mêmes fichiers chez Microsoft et vérifie chacun
  contre le SHA-256 intégré à Eidos.

[guide/tools.md](docs/guide/tools.md) détaille la configuration, les runtimes et
la sortie de chaque outil.

### Diagnostics

L'onglet Diagnostics liste les masters manquants, les archives qu'aucun plugin
ne charge, la dérive de la liste des mods et un ordre de chargement abîmé, et
après une exécution, les plugins que le journal du script extender indique comme
chargés. D'autres cartes vérifient le script extender par rapport à la version
du jeu, l'option de lancement Steam, la version de Proton,
`PROTON_ENABLE_NVAPI` pour DLSS, `enblocal.ini`, `vm.max_map_count` et le
journal de plantage de la dernière session ;
[troubleshooting.md](docs/guide/troubleshooting.md#cartes-de-diagnostic) liste
chaque carte.

*Trouver le mod à l'origine d'un problème* répète des parties test sur la moitié
des suspects à la fois, donc 200 suspects demandent environ 8 exécutions
([usage.md](docs/guide/usage.md#trouver-le-mod-à-lorigine-dun-problème)).
`eidos check <instance> [--json]` lance les vérifications qui n'ont pas besoin
de fenêtre et se termine avec le code 1 quand il trouve un problème. *Copier le
rapport* copie un rapport où votre dossier personnel est écrit `~` et votre nom
d'utilisateur `<user>`, et *Enregistrer l'arbre*, dans l'onglet Data, écrit
l'arbre Data fusionné avec la source de chaque fichier, expurgé de la même
façon.

## Jeux pris en charge

| Jeu | État | Notes |
|---|---|---|
| Skyrim Special Edition et Anniversary Edition | joué tous les jours | SKSE, préchargeurs, Creation Club, LOOT |
| Fallout 4 | câblé de bout en bout, attend des testeurs | F4SE substitué automatiquement, invalidation d'archives, ordre de chargement à astérisques, LOOT, sauvegardes `.fos` ([guide/fallout4.md](docs/guide/fallout4.md)) |
| Skyrim LE, Skyrim VR, Enderal SE, Fallout 4 VR, Starfield | câblé, attend des testeurs | |
| Fallout 3, Fallout NV, Oblivion, Morrowind | câblé, attend des testeurs | le jeu ordonne les plugins par date de fichier ; Eidos règle les dates à l'intérieur du montage seulement, un ordre par profil |
| Stellar Blade | câblé, attend des testeurs | mods Unreal `.pak` dans `~mods` |
| Stardew Valley | câblé, attend des testeurs | mods SMAPI, SMAPI étant installé séparément ; la version Windows sous Proton uniquement |
| 7 Days to Die | câblé, attend des testeurs | dossiers `Mods/` à côté du jeu |
| Crimson Desert | câblé, attend des testeurs | mods de code uniquement (ASI, ReShade, DLL de chargeur dans `bin64`) ; mods de données PAZ non pris en charge |

Un jeu est un fichier TOML, et les vôtres peuvent aller dans
`~/.config/Colony/Eidos/games/` sans recompiler
([internals/adding-games.md](../../../docs/internals/adding-games.md), en anglais).

## Installation

Il vous faut :

- Linux x86_64. Les binaires publiés exigent glibc 2.39 ou plus récent.
- FUSE 3 : `fusermount3` dans votre `PATH` et un `/dev/fuse` que votre
  utilisateur peut ouvrir.
- Un binaire 7-Zip (`7z`, `7zz` ou `7za`) pour les archives de mods.
- Un jeu Proton que sa boutique a démarré une fois, pour que son préfixe Wine
  existe. Eidos détecte la copie Steam de chaque jeu listé sous
  [Jeux pris en charge](#jeux-pris-en-charge). Il détecte aussi les copies GOG
  et Epic de Skyrim SE, les copies Epic de Fallout 3 et de Fallout: New Vegas,
  et la copie GOG de Stardew Valley, qui passent par Heroic ou Legendary.
- Les espaces de noms utilisateur non privilégiés. Quand un réglage du noyau les
  bloque (`kernel.unprivileged_userns_clone=0`, `user.max_user_namespaces=0`, ou
  `kernel.apparmor_restrict_unprivileged_userns=1` d'AppArmor), l'erreur au
  lancement le nomme et donne la commande `sudo sysctl` qui le change.

Ensuite :

1. Installez Eidos depuis Colony, ou téléchargez `eidos-linux-bundle.tar.gz`
   depuis la [dernière version](https://github.com/Project-Colony/Eidos/releases/latest),
   décompressez-le et lancez `./install.sh` (voir
   [Téléchargement direct du binaire](#téléchargement-direct-du-binaire)).
2. Dans Steam, faites un clic droit sur le jeu, ouvrez Propriétés, et réglez ses
   options de lancement sur le chemin absolu d'Eidos suivi de `%command%`, comme
   dans le tableau ci-dessous.
3. Appuyez sur Jouer. Eidos s'ouvre sur l'instance de ce jeu. Installez des
   mods, triez avec LOOT, puis appuyez sur *Lancer* pour démarrer le jeu à
   travers la vue fusionnée.

| Installation | Option de lancement ou wrapper | Guide |
|---|---|---|
| Colony | `~/.local/share/Colony/apps/Eidos/eidos-linux %command%` | [Via Colony](docs/guide/install.md#via-colony) |
| Paquet de version | `~/.local/bin/eidos-gui %command%`, ou `/usr/local/bin/eidos-gui %command%` après `./install.sh --system` | [Un paquet de version](docs/guide/install.md#un-paquet-de-version) |
| Paquet Arch | `/usr/bin/eidos-gui %command%` | [Arch](docs/guide/install.md#arch) |
| Compilation depuis les sources avec `just install` | `~/.local/bin/eidos-gui %command%` | [Depuis les sources](docs/guide/install.md#depuis-les-sources) |
| Heroic, pour les copies GOG et Epic ci-dessus | Dans les réglages du jeu dans Heroic, un wrapper avec le chemin absolu de `eidos-gui` (ou `eidos-linux`) comme exécutable et aucun argument | [Lancer le jeu](docs/guide/usage.md#lancer-le-jeu) |
| Legendary seul | `wrapper =` et le chemin absolu de `eidos-gui` (ou `eidos-linux`) dans la section `[<app>]` du jeu de `~/.config/legendary/config.ini`, ou dans `[default]` | [Lancer le jeu](docs/guide/usage.md#lancer-le-jeu) |

### Via Colony (recommandé)

Cherchez Eidos dans [Colony](https://github.com/Project-Colony/Colony) et
installez-le. Les mises à jour arrivent par le lanceur. Colony installe un seul
fichier, `eidos-linux` : la fenêtre, et aussi la ligne de commande `eidos` quand
il est appelé à travers un lien nommé `eidos`. Ce fichier ne contient ni
l'utilitaire d'aperçu des modèles NIF, ni les runtimes Microsoft du paquet de
version. Sans l'utilitaire, le volet d'aperçu affiche un avis et tout le reste
fonctionne, et Eidos télécharge un runtime chez Microsoft quand vous installez
les prérequis d'un outil. [install.md](docs/guide/install.md#via-colony)
explique le lien `eidos` et le gestionnaire de téléchargements Nexus.

### Arch Linux

Eidos n'est pas sur l'AUR. Depuis un clone de ce dépôt, le PKGBUILD compile la
branche `main` actuelle sous forme de paquet `eidos-git` :

```bash
cd packaging && makepkg -si
```

Il installe `eidos`, `eidos-gui`, `eidos-nif-preview`, `eidos-fuse` et
`eidos-launch` dans `/usr/bin`, avec un gestionnaire `nxm://` pour tout le
système, une entrée de bureau et les icônes, et dépend de `fuse3`, `7zip` et
`xdg-utils`. Il ne fournit pas de dossier `runtimes/`, donc les runtimes
Microsoft sont téléchargés quand un outil en a besoin. Pour mettre à jour,
relancez `makepkg -si`.

### Téléchargement direct du binaire

Téléchargez un fichier depuis la
[dernière version](https://github.com/Project-Colony/Eidos/releases/latest) :

| Fichier | Ce que c'est |
|---|---|
| `eidos-linux` | tout le programme en un seul fichier, tel que Colony l'installe |
| `eidos-linux-bundle.tar.gz` | `eidos`, `eidos-gui`, l'utilitaire d'aperçu NIF, les installateurs de Visual C++ 2015-2022 et du .NET 8 Desktop Runtime et le runtime .NET 10, les icônes, les mentions de licence et un installateur qui enregistre l'entrée de bureau et le gestionnaire de téléchargements Nexus |

Vérifiez d'abord le téléchargement, comme le montre la
[politique de signature du code](#politique-de-signature-du-code), puis :

```bash
tar xzf eidos-linux-bundle.tar.gz
cd eidos-linux-bundle
./install.sh
```

L'installateur met les binaires dans `~/.local/bin` sans sudo et copie le dossier
`runtimes/` du paquet vers `~/.local/share/Colony/Eidos/runtimes`. Ses options
(`--system`, `--bindir DIR`, `--from DIR`, et `--cap` pour le passthrough FUSE
expérimental) sont décrites dans
[install.md](docs/guide/install.md#un-paquet-de-version).

Eidos ne se met pas à jour tout seul. Pour mettre à jour, lancez le `install.sh`
du nouveau paquet ([Mises à jour](docs/guide/install.md#mises-à-jour) donne les
autres façons de faire). Quand une version plus récente est sortie, un lien vers
ses notes de version apparaît après Aide dans la barre de menus ; la ligne
Vérification de version sous [Confidentialité](#confidentialité) dit quand
Eidos vérifie.

### Compiler depuis les sources

```bash
git clone https://github.com/Project-Colony/Eidos && cd Eidos
just build
just install
```

Exige Rust 1.100 ou plus récent, ainsi que `just`, CMake 3.20+ et un compilateur
C++17 pour l'utilitaire d'aperçu NIF. `just build` utilise le profil release,
avec une seule unité de génération de code et une LTO complète, et
`just profile=dev build` compile plus vite.
[install.md](docs/guide/install.md#depuis-les-sources) donne les temps de
compilation, la taille des binaires et les commandes sans `just`.

### Options de lancement Steam

Eidos s'exécute comme commande de lancement du jeu, et c'est ainsi qu'il monte
avant que le jeu démarre. La plupart des configurations n'ont besoin que de
cette ligne :

```
~/.local/bin/eidos-gui %command%
```

> [!IMPORTANT]
> Steam ne lit pas votre `PATH`. Écrivez le chemin absolu de votre installation,
> tel que le donne le tableau sous [Installation](#installation). Depuis Colony,
> c'est `~/.local/share/Colony/apps/Eidos/eidos-linux`.

Si vous ouvrez Eidos vous-même au lieu d'appuyer sur Jouer, *Lancer* confie le
jeu à sa boutique : il exécute `steam -applaunch <appid>`, ouvre un lien
`heroic://launch`, ou exécute `legendary launch <app>`. La boutique applique
alors l'option de lancement ou le wrapper et redémarre Eidos, et vous appuyez
sur *Lancer* dans cette fenêtre. Quand le réglage de la boutique manque,
*Lancer* ne démarre rien et indique quel réglage ajouter. Avec *Lancer le jeu
directement quand une boutique ouvre Eidos* (Préférences, désactivé par défaut),
Eidos lance les vérifications de Diagnostics et démarre le jeu sans montrer sa
fenêtre quand rien ne demande d'attention.

Les variables d'environnement se placent devant cette ligne. Vous pouvez les
combiner.

| Pour obtenir | Mettez devant la ligne |
|---|---|
| DLSS avec Community Shaders | `PROTON_ENABLE_NVAPI=1`. Sans elle, DLSS ne démarre pas et aucune erreur n'apparaît ; la liste complète est dans [guide/graphics.md](docs/guide/graphics.md) |
| un compteur d'IPS à l'écran | `DXVK_HUD=fps` |
| l'interpolation d'images au niveau du pilote, sans mod (RTX 40/50) | `NVPRESENT_ENABLE_SMOOTH_MOTION=1`, jamais en même temps que la génération d'images de Community Shaders |
| des journaux détaillés pour un rapport de bug | `EIDOS_LOG=debug` (les journaux de session vont dans `~/.local/share/Colony/Eidos/logs/`) |
| ce lancement épinglé à une instance portable | `EIDOS_INSTANCE=/chemin/vers/dossier`. Sans elle, Eidos ouvre l'instance utilisée en dernier |
| la fenêtre pour un lancement alors que *Lancer le jeu directement* est activé | `EIDOS_WINDOW=1` |

Pour Community Shaders avec DLSS et la génération d'images, la ligne devient :

```
PROTON_ENABLE_NVAPI=1 ~/.local/bin/eidos-gui %command%
```

Les mêmes variables peuvent aller dans les variables de lancement d'un profil,
ce qui les garde par profil et les applique aussi aux exécutions d'outils
([usage.md](docs/guide/usage.md#variables-et-wrappers-par-profil)). Les
interrupteurs de débogage du montage (`EIDOS_FUSE_STATS`, `EIDOS_FUSE_THREADS`,
`EIDOS_FUSE_TRACE`, et les bascules de bissection du cache et de l'index) sont
dans [troubleshooting.md](docs/guide/troubleshooting.md#diagnostiquer-le-vfs),
et
[Pourquoi le passthrough est désactivé par défaut](docs/guide/troubleshooting.md#pourquoi-le-passthrough-est-désactivé-par-défaut)
traite de `EIDOS_FUSE_PASSTHROUGH`.

## Documentation

Tout est dans [docs/](../../../docs/), indexé selon le lecteur dans
[docs/README.md](docs/README.md). Les pages dont la plupart des gens ont
besoin :

| Document | Ce qu'il couvre |
|---|---|
| [guide/install.md](docs/guide/install.md) | installer Eidos sur votre machine et y faire pointer Steam |
| [guide/usage.md](docs/guide/usage.md) | la ligne de commande et la GUI, de bout en bout |
| [guide/tools.md](docs/guide/tools.md) | xEdit, BodySlide, DynDOLOD : les ajouter, et les runtimes que leur nom désigne |
| [guide/fallout4.md](docs/guide/fallout4.md) | Fallout 4 : pourquoi il n'a besoin d'aucune astuce de lancement, les branches de version, le plantage des débris d'armes sur NVIDIA |
| [guide/graphics.md](docs/guide/graphics.md) | Community Shaders, DLSS et la génération d'images : l'option de lancement, et les réglages qui les arrêtent sans erreur |
| [guide/troubleshooting.md](docs/guide/troubleshooting.md) | quand quelque chose semble anormal : interrupteurs, compteurs, problèmes connus |

[SECURITY.md](../../../SECURITY.md) (en anglais) contient la politique de
sécurité et la façon de signaler une vulnérabilité.

## Traductions

Les pages dont un joueur a besoin sont traduites en 15 langues. L'anglais fait
foi : quand une traduction le contredit, c'est le fichier anglais qui a raison.

[Français](README.md) | [Русский](../ru/README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | [Português (BR)](../pt-BR/README.md) | [简体中文](../zh-CN/README.md) | [Polski](../pl/README.md) | [Italiano](../it/README.md) | [Українська](../uk/README.md) | [日本語](../ja/README.md) | [繁體中文](../zh-TW/README.md) | [Čeština](../cs/README.md) | [한국어](../ko/README.md) | [Türkçe](../tr/README.md) | [Nederlands](../nl/README.md)

Tout le reste est en anglais : `docs/internals/`, `docs/project/`,
`CHANGELOG.md` et `SECURITY.md`. Chaque traduction porte l'empreinte du fichier
anglais dont elle est issue, et la CI échoue tant qu'une traduction périmée n'a
pas été mise à jour et réestampillée
([internals/contributing.md](../../../docs/internals/contributing.md#build-and-test), en anglais).

## Politique de signature du code

Chaque fichier publié est signé par l'organisation Project Colony dans la CI,
jamais sur la machine d'un développeur. À côté de chaque fichier, sur la page de
la version :

| Fichier | Ce que c'est |
|---|---|
| `<asset>.sig` | une signature ed25519 du fichier, faite avec la clé de publication de l'organisation |
| `<asset>.meta` | trois lignes qui lient le fichier à son nom, à son sha256 et au numéro de version |
| `<asset>.meta.sig` | une signature ed25519 du `.meta` |

La clé privée est un secret de l'organisation, utilisé uniquement par le
[workflow sign-and-publish](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/.github/workflows/sign-and-publish.yml)
partagé, dans une tâche qui ne compile rien ; les tâches qui compilent Eidos ne
la voient jamais. Colony vérifie les trois fichiers avant d'installer ou de
mettre à jour Eidos, et refuse une version plus ancienne que celle installée.
Pour vérifier vous-même un téléchargement avec OpenSSL 3 (les mêmes commandes
valent pour chaque fichier) :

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

Comment les versions sont compilées, signées et publiées :
[design/releases.md](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/design/releases.md#5-signing) (en anglais).

## Confidentialité

Eidos n'envoie ni télémétrie, ni statistiques d'utilisation, ni rapports de
plantage. Il ne se connecte qu'aux serveurs de ce tableau, et seulement pour
l'action qui y est indiquée. Le mode hors ligne (Préférences, Nexus) arrête toute
connexion à Nexus et la vérification quotidienne de version.

| Donnée | Stockée ou envoyée | Où, et pourquoi |
|---|---|---|
| Préférences, liste d'instances, définitions de jeux et manifestes d'extensions | stockés | `~/.config/Colony/Eidos/` |
| Instances, runtimes d'outils, journaux de session | stockés | `~/.local/share/Colony/Eidos/`, ou le dossier choisi pour une instance portable |
| Masterlists LOOT | stockées | `~/.cache/Colony/Eidos/loot/` |
| Vérification de version | envoyée | Au démarrage, au plus une fois par jour, une requête vers `api.github.com/repos/Project-Colony/Eidos/releases/latest`. Eidos lit seulement l'étiquette de la version et ne télécharge rien. Elle est activée par défaut et se coupe dans les Préférences, et elle est ignorée en mode hors ligne et pour une copie installée sous `/usr` hors de `/usr/local`, qu'un gestionnaire de paquets met à jour. [Déclaration de confidentialité de GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Connexion à Nexus | envoyée | Se connecter ouvre `users.nexusmods.com` dans votre navigateur, qui renvoie le résultat à un écouteur qu'Eidos ouvre sur `127.0.0.1` pour cette seule connexion. Eidos l'échange ensuite contre des jetons sur `users.nexusmods.com/oauth/token` et récupère les clés publiques avec lesquelles Nexus les signe. [Politique de confidentialité de Nexus Mods](https://help.nexusmods.com/article/20-privacy-policy) |
| Identifiants Nexus | stockés | Les jetons d'accès et de renouvellement, dans `~/.config/Colony/Eidos/nexus.ini` avec le mode 0600. Une ligne `api_key=` écrite là par un Eidos plus ancien est conservée mais jamais lue. Vous pouvez la supprimer. |
| Requêtes Nexus | envoyées | `api.nexusmods.com`, quand vous utilisez une fonction Nexus : le nom de votre compte et votre statut premium, les détails des mods et des fichiers, les vérifications de mises à jour, les collections et les liens de téléchargement. Vos approbations et vos mods suivis sont lus à chaque vérification de mises à jour et écrits quand vous appuyez sur Recommander ou Suivre. Les prérequis, descriptions et journaux des modifications des mods, ainsi que la recherche de collections, vont à `api.nexusmods.com/v2/graphql`. Chaque requête porte votre jeton d'accès et indique Eidos et sa version. |
| Téléchargements Nexus | envoyés | Les fichiers que vous demandez, depuis l'hôte CDN de Nexus que nomme le lien de téléchargement, enregistrés dans le dossier de téléchargements de l'instance avec un `.meta` au format MO2 à côté de chacun. |
| Liens `nxm://` | stockés | `eidos nxm --register`, que `install.sh` lance pour vous, écrit `~/.local/share/applications/eidos-nxm.desktop` et en fait le gestionnaire `nxm://` via `xdg-mime`, si bien que le bouton Mod Manager Download du site transmet son lien à Eidos. Le paquet Arch installe la même entrée pour tout le système. |
| Masterlists LOOT | envoyées | `raw.githubusercontent.com/loot/...`, au premier tri LOOT d'un jeu et chaque fois que vous demandez une mise à jour. Rien de ce qui vous concerne n'est envoyé. [Déclaration de confidentialité de GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Runtimes des outils | envoyés | Seulement quand vous installez les prérequis d'un outil, et seulement pour ce que le paquet de version ne fournissait pas (le fichier unique `eidos-linux` et une compilation depuis les sources ne fournissent rien) : le runtime .NET 10 depuis `builds.dotnet.microsoft.com` et les installateurs Visual C++ et .NET 8 depuis `download.visualstudio.microsoft.com`, chacun refusé s'il ne correspond pas au SHA-256 intégré à Eidos ; le SDK .NET 10, toujours depuis `builds.dotnet.microsoft.com` et vérifié de la même façon ; et `winetricks` pour les autres prérequis (.NET Framework 4.8, XACT, .NET 6 et 7), qui télécharge ce qu'il installe depuis Microsoft et les autres hôtes qu'utilise winetricks. [Déclaration de confidentialité de Microsoft](https://www.microsoft.com/en-us/privacy/privacystatement) |
| Journaux de session | stockés | `~/.local/share/Colony/Eidos/logs/`, mode 0600 : dix sessions par instance, effacées au bout de 30 jours. Votre dossier personnel y est écrit `~` et votre nom d'utilisateur `<user>`, si bien qu'un journal peut être collé tel quel dans un ticket. Ils ne quittent jamais votre machine à moins que vous ne les envoyiez. |
| Fiches d'exécution | stockées | `<instance>/logs/sessions/` : pour chaque exécution de jeu ou d'outil, le profil, les mods activés avec leurs versions et leurs identifiants de fichier Nexus, l'ordre des plugins, une somme de contrôle de chaque INI du profil, les versions du jeu et d'Eidos, le code de sortie et les sauvegardes créées par l'exécution. Les 50 plus récentes sont gardées, `eidos sessions` les lit, et `eidos pack` les laisse de côté. Elles restent sur votre machine. |
| Rapports de mise à jour | stockés | `<instance>/logs/updates/<mod>.json` : ce que la dernière mise à jour ou le dernier remplacement (Remplacer) a changé dans le dossier de ce mod. `eidos pack` les laisse de côté. |
| Raccourcis | stockés | `install.sh` écrit `eidos.desktop` et ses icônes sous `~/.local/share` ; un raccourci d'outil ou de profil que vous créez va dans `~/.local/share/applications`. |
| Notifications de bureau | ni l'un ni l'autre | Désactivées par défaut. Activées, elles vont au service de notifications de votre bureau par D-Bus (`org.freedesktop.Notifications`) et nomment la tâche qui s'est terminée. |
| Liens que vous ouvrez | ni l'un ni l'autre | Les pages de mods et les autres liens s'ouvrent dans votre propre navigateur via `xdg-open`. |
| Extensions | ni l'un ni l'autre | Les [extensions](docs/guide/extensions.md) que vous installez s'exécutent comme des programmes distincts sur votre machine. Ce tableau ne couvre pas ce qu'elles font. |

## Licence

Le code original d'Eidos est sous licence GPL-3.0-or-later ; voir
[LICENSE](../../../LICENSE). Les parties suivantes sont sous GPL-3.0 sans
l'option « or later » :

- les traductions de scripts OMOD dans `eidos-install` ; voir leurs
  [crédits d'origine](../../../crates/eidos-install/src/install/omod/known_handlers/UPSTREAM.md) ;
- l'utilitaire `eidos-nif-preview`, construit sur la bibliothèque nifly
  intégrée au dépôt ; voir les [licences et crédits de ses composants](../../../crates/eidos-nif-preview/UPSTREAM.md) ;
- les crates `esplugin` et `libloadorder` auxquelles le code de l'ordre de
  chargement est lié, qui déclarent `GPL-3.0`.

Les autres crates Rust présentes dans les binaires gardent leurs propres
licences (MIT, Apache-2.0, BSD et similaires). Le paquet de version porte leurs
mentions dans `licenses/crates/`, avec un index de chaque crate et de sa
licence.

Les binaires embarquent aussi huit des DLL redistribuables DirectX de Microsoft
(`d3dcompiler_47`, `d3dcompiler_43`, `d3dx9_43` et `d3dx11_43`, en 32
et 64 bits), stockées compressées en gzip (7,9 Mo au lieu de 17,9 Mo). Eidos les
décompresse dans le préfixe du jeu quand un mod ou un outil en a besoin. Elles
restent sous les conditions de redistribution de Microsoft ; voir leur
[provenance](../../../crates/eidos-gamefeatures/assets/PROVENANCE.md).

Le paquet de version porte aussi, sous `runtimes/`, les installateurs de Visual
C++ 2015-2022, l'installateur du .NET 8 Desktop Runtime et l'archive zip du
runtime .NET 10, tels que Microsoft les publie. Leurs conditions sont dans
`licenses/microsoft-runtimes/` (`vc_redist.txt`, `dotnet.txt`).

### Remerciements

- [ModOrganizer2](https://github.com/ModOrganizer2/modorganizer) et
  [usvfs](https://github.com/ModOrganizer2/usvfs) : Eidos suit leur
  comportement, et sa compatibilité avec MO2 a été vérifiée d'après leur code
  source
- [LOOT](https://loot.github.io/) : le moteur de tri, via libloot
- [Fluorine-Manager](https://github.com/SulfurNitride/Fluorine-Manager),
  [Limo](https://github.com/limo-app/limo) et les autres gestionnaires Linux :
  [project/landscape.md](../../../docs/project/landscape.md) compare Eidos à
  chacun d'eux
