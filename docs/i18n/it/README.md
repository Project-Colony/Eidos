<!-- eidos-i18n: source=README.md sha=38e5a9b2ca920843d915c64d86cd6b89d8719221 -->

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/brand/png/eidos-logo-1024.png">
  <img src="../../../assets/brand/png/eidos-logo-light-1024.png" alt="Logo di Eidos: una E dalle barre spezzate accanto a una losanga vuota" width="280">
</picture>

# Eidos

Un gestore di mod nativo per Linux che funziona come Mod
Organizer 2 e non scrive mai nella cartella del gioco.

[![Latest release](https://img.shields.io/github/v/release/Project-Colony/Eidos?label=release&color=801f2c)](https://github.com/Project-Colony/Eidos/releases/latest)
[![CI](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-801f2c)](../../../LICENSE)
[![Platform: Linux](https://img.shields.io/badge/platform-linux-801f2c)](#installazione)
[![Colony app: system](https://img.shields.io/badge/Colony-system-801f2c)](https://github.com/Project-Colony/Colony)

[Installazione](#installazione) | [Opzioni di avvio Steam](#opzioni-di-avvio-steam) | [Giochi supportati](#giochi-supportati) | [Documentazione](docs/README.md) | [Traduzioni](#traduzioni) | [Privacy](#privacy) | [Rilasci](https://github.com/Project-Colony/Eidos/releases)

</div>

Su Linux, Mod Organizer 2 gira sotto Wine. Limo scrive link nella cartella del
gioco, e Fluorine-Manager monta una vista delle tue mod che ogni programma del
sistema può vedere. Eidos è un programma nativo che costruisce una vista unita
delle tue mod a ogni avvio: un mount FUSE dentro uno spazio dei nomi di mount che
vedono solo i processi del gioco. Nulla viene copiato nella cartella del gioco,
quindi un crash non lascia niente da ripulire. Eidos ha definizioni di gioco per
Skyrim, Fallout, Oblivion, Morrowind, Starfield ed Enderal, e per Stellar Blade,
Stardew Valley, 7 Days to Die e Crimson Desert.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/screenshots/main-window.png">
  <img src="../../../assets/screenshots/main-window-light.png" alt="La finestra principale di Eidos su un'istanza di Skyrim Special Edition. A sinistra: la lista delle mod in ordine di priorità, raggruppata sotto separatori colorati chiamati Essentials, User Interface e Gameplay, con la riga Overwrite in fondo. A destra: la scheda Plugins con l'ordine di caricamento, l'indice di mod di ogni plugin e un pulsante Sort with LOOT." width="100%">
</picture>

> [!NOTE]
> L'autore gioca ogni giorno a Skyrim SE attraverso Eidos, con SKSE, preloader per
> script extender, Creation Club, ordini di caricamento ordinati da LOOT e
> salvataggi per profilo. Finora è l'unica famiglia di giochi provata nel gioco
> vero. Altri dieci giochi Bethesda e altri quattro giochi sono collegati e
> cercano collaudatori (vedi [Giochi supportati](#giochi-supportati)).
> I risultati con quei giochi vanno nell'[issue tracker](https://github.com/Project-Colony/Eidos/issues).

## Perché Eidos

- La vista unita sta in uno spazio dei nomi di mount privato che solo l'albero dei
  processi del gioco può vedere. Gli altri programmi, un secondo gioco compreso,
  vedono la vera cartella del gioco. Quando il gioco esce o viene ucciso, o la
  macchina perde la corrente, lo spazio dei nomi sparisce con i suoi processi.
- Ogni profilo ha i propri `modlist.txt`, `plugins.txt`, `loadorder.txt`, INI e
  salvataggi, sopra una sola cartella `mods/` condivisa da tutti i profili.
  All'avvio i file dei plugin e la cartella dei salvataggi del profilo vengono
  montati in bind sopra i percorsi del gioco, così cambiare profilo cambia insieme
  l'ordine di caricamento e i salvataggi.
- Eidos non installa helper setuid né demoni di sistema, e non richiede né
  `sudo setcap` né modifiche a `/etc/fuse.conf`. Il demone FUSE gira come il tuo
  utente per un solo avvio ed esce con il gioco.
- Prima di ogni esecuzione Eidos salva un'istantanea dell'ordine di caricamento. Se
  un crash rovina `plugins.txt`, la scheda Diagnostics lo confronta con
  l'istantanea, e *Restore the pre-session order* rimette il vecchio ordine. Se il
  gioco lascia un `plugins.txt` con tutti i plugin disattivati, Eidos mantiene
  l'ordine di caricamento del profilo e mostra il motivo.
- *Test run* avvia il gioco con le mod del profilo, senza mod, oppure solo con le
  mod attive selezionate e i loro master. I salvataggi, le modifiche agli INI, lo
  stato dei plugin, l'output dell'Overwrite e i log di quell'esecuzione vanno in
  `<instance>/test-run/`, e quando il gioco esce tieni o butti ciascun gruppo. Le
  scritture fuori da questi, come quelle nel registro di Wine, non vengono
  reindirizzate ([Esecuzioni di prova](docs/guide/usage.md#esecuzioni-di-prova)).
- Eidos indicizza gli strati in sola lettura una volta al mount, quindi trovare un
  file è una sola ricerca hash invece di un controllo in ogni cartella di mod. Su
  una vera istanza di Skyrim SE giocata normalmente, il caricamento di un
  salvataggio è passato da circa 20 secondi a 6 o 7, e le scansioni di cartelle di
  una sessione da 5,6 milioni a 335 mila
  ([internals/performance.md](../../../docs/internals/performance.md), in inglese).

### Come si confronta

| | Eidos | MO2 in Wine | Fluorine-Manager | Limo / deployer a link |
|---|---|---|---|---|
| Il gestore gira in modo nativo | sì | no, un'app Windows in Wine | sì (port Qt) | sì |
| Cartella del gioco intatta | sì, sempre | sì | sì | no, ci vengono scritti dentro dei link |
| Vista unita visibile a | solo il gioco | solo il gioco | tutto il sistema | n/d |
| Pulizia necessaria dopo un crash | nessuna | nessuna | recupero dei mount rimasti | un-deploy manuale |
| Root mod (ENB, preloader) | sì, in modo nativo | serve un plugin | serve un plugin | parziale |
| Privilegi richiesti | nessuno | nessuno | modifica di `/etc/fuse.conf` | nessuno |

[project/landscape.md](../../../docs/project/landscape.md) (in inglese) ha una
tabella più lunga con ogni approccio per Linux.

## Funziona come Mod Organizer 2

La finestra principale ha il layout a due pannelli di MO2. La lista delle mod a
sinistra è in ordine di priorità: una mod più in basso nella lista vince i
conflitti di file contro le mod sopra di lei. La riga Overwrite in fondo vince
contro tutte. Contiene i file che il gioco e i tuoi strumenti scrivono attraverso
la vista unita. Il pannello di destra ha la scheda Plugins con l'ordine di
caricamento, e le schede Data, Conflicts, Overwrite, Archives, Saves, Downloads e
Diagnostics. Profili, separatori, categorie e la procedura guidata del primo avvio
funzionano come in MO2.

Eidos legge e scrive i file di MO2, quindi una configurazione MO2 si porta con sé:

- Una lista Wabbajack installata con CLF3 o Jackify, o un'altra istanza MO2, si
  apre come istanza portatile di Eidos. Eidos legge la sua cartella `mods/`, ogni
  `profiles/<name>/modlist.txt` e le liste dei plugin, e mantiene il suo
  `ModOrganizer.ini`.
- Eidos modifica il `meta.ini` di una mod sul posto e lascia identica byte per byte
  ogni chiave che non cambia, così la versione, l'id Nexus, la categoria e
  l'endorsement venuti da MO2 restano come erano.
- Un file nascosto prende il suffisso `.mohidden` di MO2, il catalogo delle
  categorie è `categories.dat` e `nexuscatmap.dat` di MO2, e ogni download da Nexus
  riceve accanto un file `.meta` in formato MO2.
- *Import from MO2*, nel menu del profilo, riprende l'ordine delle mod e l'ordine
  di caricamento di un profilo MO2 (`eidos import <game> <mo2-profile>` in un
  terminale). *Import from ModOrganizer.ini*, nella finestra Executables, aggiunge
  gli strumenti di una lista Wabbajack o di un'istanza MO2
  (`eidos tool <game> import-mo2 --write`). `eidos export` scrive il formato CSV di
  MO2.

## Un avvio, passo per passo

```mermaid
flowchart TB
    accTitle: Come funziona un avvio attraverso Eidos
    accDescr: Lo store avvia eidos-gui, che esegue eidos play. eidos play crea uno spazio dei nomi di mount privato che contiene un'unione FUSE dell'Overwrite, delle mod e della cartella Data del gioco, al percorso Data del gioco. Il gioco legge la vista unita e le sue scritture finiscono nell'Overwrite. Gli altri programmi vedono solo la vera cartella del gioco, in cui non si scrive mai.

    STORE["Steam, Heroic o Legendary<br/>eidos-gui %command% o wrapper"]
    GUI["eidos-gui<br/>la finestra, non monta nulla"]
    CLI["eidos play<br/>monta, avvia il gioco, smonta"]

    subgraph NS["Spazio dei nomi di mount privato, uno per avvio"]
        subgraph STACK["Unione Data, strato più alto per primo"]
            OW["Overwrite<br/>lo strato scrivibile"]
            MODS["Mod attive<br/>per priorità, vince quella più in alto"]
            BASE["Data del gioco<br/>strato più basso"]
        end
        VIEW["Vista unita<br/>FUSE, al percorso Data del gioco"]
        GAME["Proton e il gioco"]
    end

    DISK[("Cartella del gioco su disco<br/>mai scritta")]
    OTHER["Altri programmi<br/>gestore file, backup, un secondo gioco"]

    STORE --> GUI
    GUI -->|Run| CLI
    CLI -->|crea| NS
    OW ~~~ MODS ~~~ BASE
    STACK --> VIEW
    VIEW -->|servita a| GAME
    GAME -.->|file nuovi e modificati| OW
    DISK -.->|bind mount| BASE
    OTHER -->|vedono solo| DISK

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

I riquadri bordeaux sono parti di Eidos. L'Overwrite, con il bordo color rame, è
l'unico strato scrivibile.

1. Lo store avvia `eidos-gui` con il comando del gioco: Steam tramite l'opzione di
   avvio del gioco, Heroic o Legendary tramite Eidos impostato come wrapper del
   gioco. Non è ancora montato nulla.
2. *Run* avvia `eidos play`, che crea uno spazio dei nomi di mount privato.
3. Lì dentro, `eidos play` monta in bind la vera cartella Data del gioco
   nell'istanza come strato più basso e monta la vista unita al percorso Data del
   gioco: le mod attive sopra la cartella Data in ordine di priorità, e l'Overwrite
   in cima come unico strato scrivibile.
4. I salvataggi e i file dei plugin del profilo vengono montati in bind sopra i
   percorsi del gioco. Una seconda unione copre la radice del gioco quando servono
   root mod.
5. Proton e il gioco partono dentro lo spazio dei nomi, dal comando passato dallo
   store. Eidos non avvia mai il gioco da sé con Proton. Quando il gioco esce, lo
   spazio dei nomi e i suoi mount spariscono con lui.

[internals/architecture.md](../../../docs/internals/architecture.md) (in inglese)
spiega il design e perché usa FUSE.

## Cosa fa

<table>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/conflicts-pane.png" width="100%" alt="Scheda Conflicts: le sette mod in conflitto con quanti dei loro file contesi vince ciascuna, poi gli otto file di texture contesi della mod selezionata, Skyrim 202X, ognuno segnato con wins it o loses to Cathedral Landscapes o Majestic Mountains, e un conflitto tra membri di archivio con il suo vincitore"><br><sub>Conflicts: ogni file conteso e la mod che lo vince</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/executables-dialog.png" width="100%" alt="La finestra Executables con DynDOLOD selezionato: il suo percorso, i suoi prerequisiti con tre DLL incluse in Eidos e .NET 10 non trovato, Capture output into lasciato su Overwrite, e i pulsanti Pin to top, Hide from picker e Desktop shortcut"><br><sub>Executables: i prerequisiti di uno strumento e dove va il suo output</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/data-pane.png" width="100%" alt="Scheda Data: la cartella Data unita come albero, con la mod o l'Overwrite che fornisce ogni cartella e file, e i pulsanti Reveal, View e Hide su ogni riga"><br><sub>Data: la vista unita come albero, e la mod da cui viene ogni file</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/diagnostics-pane.png" width="100%" alt="Scheda Diagnostics senza problemi trovati: riquadri per i file del gioco con un pulsante Freeze this version, la dimensione della finestra, il passthrough FUSE, nove plugin i cui limiti di record non è stato possibile verificare, i master, i file generati rimasti nell'Overwrite, la versione di Proton con un pulsante Rebuild prefix, un archivio che nessun plugin carica, e gli otto plugin dello script extender che sono stati caricati"><br><sub>Diagnostics: cosa viene controllato prima e dopo un'esecuzione</sub></td>
  </tr>
  <tr>
    <td colspan="2" valign="top"><img src="../../../assets/screenshots/fomod-installer-top.jpg" width="100%" alt="Un installatore FOMOD al passo 1 di 2: una scelta tra texture 1K, 2K o 4K, due extra facoltativi, un'immagine di anteprima dell'opzione selezionata e la sua descrizione"><br><sub>Un installatore FOMOD, con l'immagine e la descrizione dell'opzione</sub></td>
  </tr>
</table>

### Mod e plugin

- Eidos installa archivi semplici, procedure guidate FOMOD, pacchetti BAIN di Wrye
  Bash, contenitori OMOD con script OBMM supportati, e tutto il resto attraverso un
  selettore manuale. Reinstallare o aggiornare una mod FOMOD apre la procedura
  guidata con le risposte della sua ultima installazione.
- Le root mod (preloader per script extender, ENB, Engine Fixes) funzionano senza
  un plugin Root Builder.
- L'ordine di caricamento ha l'ordinamento LOOT integrato, gli indici delle mod come
  li calcola il gioco, gli avvisi sui master mancanti, e i tuoi DLC e i contenuti
  Creation Club come righe non gestite. I plugin che LOOT segnala come sporchi
  vengono puliti dal QuickAutoClean di xEdit in una mod `Cleaned plugins`, mai sul
  posto.
- Ctrl+Z e Ctrl+Shift+Z annullano e ripetono le modifiche alla lista delle mod e
  all'ordine di caricamento. Per i salvataggi di Skyrim e Fallout 4, disattivare o
  rimuovere una mod usata da uno dei tre salvataggi più recenti del profilo chiede
  prima conferma e nomina i plugin.

Le colonne, i filtri e i gesti del mouse della lista delle mod sono in
[usage.md](docs/guide/usage.md#lelenco-delle-mod), e ogni scheda della finestra in
[Le schede](docs/guide/usage.md#le-schede).

### Istanze e profili

- Un'istanza è globale, tenuta sotto `~/.local/share/Colony/Eidos/instances/`,
  oppure portatile: una cartella autonoma che puoi mettere ovunque e spostare, come
  le istanze portatili di MO2. La finestra, l'avvio da Steam e ogni comando della
  CLI usano quella che hai usato per ultima, e ogni comando accetta la cartella di
  un'istanza al posto di un id di gioco
  ([usage.md](docs/guide/usage.md#istanze-globali-e-portatili)).
- I salvataggi appartengono al profilo. Per i salvataggi di Skyrim e Fallout 4,
  Eidos confronta ogni salvataggio con i tuoi plugin attuali e offre un pulsante
  che attiva ciò che gli serve. Dopo ogni sessione i salvataggi più recenti vengono
  ricopiati nel prefisso per Steam Cloud.
- Un'istanza può avviare il gioco da una copia della sua cartella: la copia propria
  di una lista Wabbajack, o quella creata da *Freeze this version*, così un
  aggiornamento dello store non cambia i file con cui gira il gioco
  ([usage.md](docs/guide/usage.md#file-di-gioco-linstallazione-dello-store-o-una-copia)).
- Un profilo può portare variabili di avvio e wrapper per le sue esecuzioni del
  gioco e degli strumenti, e *Backups* tiene punti di ripristino della sua lista
  delle mod, del suo ordine di caricamento e dei suoi INI. `eidos sessions` elenca
  le esecuzioni registrate e ne confronta una con lo stato attuale.
- Eidos 1.18.4 e le versioni precedenti tenevano i loro file in `~/.config/eidos/`,
  `~/.local/share/eidos/` e `~/.local/state/`. Il primo avvio di una versione più
  recente li trasferisce nelle cartelle Colony elencate in [Privacy](#privacy)
  ([internals/paths.md](../../../docs/internals/paths.md#moving-off-the-old-layout), in inglese).

### Nexus

- L'accesso a Nexus, nel tuo browser, permette a Eidos di ricevere i link Mod
  Manager Download del sito, controllare gli aggiornamenti e mostrare gli autori.
  `eidos nxm --register`, che `install.sh` esegue per te, rende Eidos il gestore di
  `nxm://`.
- Un aggiornamento segue la catena dei successori che l'autore ha impostato su
  Nexus e sostituisce la cartella della mod con il nuovo file, con l'offerta di un
  backup della vecchia. La mod mantiene la sua priorità e il suo stato di
  attivazione, e le risposte FOMOD memorizzate all'installazione vengono ripetute.
- Le collezioni si installano dalle loro ricette, con avanzamento ripristinabile e
  un rapporto sui passaggi che Eidos non supporta. Con un account gratuito, Eidos
  apre a turno la pagina Nexus di ogni file obbligatorio mancante, e tu premi il
  pulsante di download della pagina
  ([usage.md](docs/guide/usage.md#installare-una-collezione-di-nexus)).
- *Offline mode* (Preferences, Nexus) blocca l'accesso a Nexus e il controllo
  giornaliero dei rilasci.

### Strumenti

- xEdit, BodySlide, DynDOLOD e altri strumenti di modding girano attraverso la
  vista unita dentro il prefisso Wine del gioco (il prefisso Proton di Steam, o
  quello che Heroic ha preparato). Ciò che scrivono finisce nell'Overwrite, e
  *Create mod...* lo sposta in una nuova mod.
- Per Skyrim SE, Eidos trova SSEEdit, SSEEdit QuickAutoClean, PGPatcher, Pandora,
  Nemesis, FNIS, BodySlide, DynDOLOD, TexGen, xLODGen, Synthesis e BethINI Pie
  nella cartella del gioco, dentro una mod, o nella cartella degli strumenti che
  tieni accanto ai tuoi giochi, ciascuno con i runtime di cui ha bisogno. Gli altri
  giochi hanno la propria lista.
- Non viene scaricato nulla finché non installi i prerequisiti di uno strumento. Il
  pacchetto di rilascio include gli installatori di Visual C++ 2015-2022 e .NET 8
  Desktop Runtime di Microsoft e il runtime .NET 10. Senza il pacchetto, Eidos
  scarica gli stessi file da Microsoft e verifica ciascuno rispetto allo SHA-256
  integrato in Eidos.

[guide/tools.md](docs/guide/tools.md) tratta la configurazione, i runtime e
l'output di ogni strumento.

### Diagnostica

La scheda Diagnostics elenca i master mancanti, gli archivi che nessun plugin
carica, la deriva della lista delle mod e un ordine di caricamento danneggiato, e
dopo un'esecuzione i plugin che il log dello script extender elenca come caricati.
Altri riquadri controllano lo script extender rispetto alla versione del gioco,
l'opzione di avvio di Steam, la versione di Proton, `PROTON_ENABLE_NVAPI` per DLSS,
`enblocal.ini`, `vm.max_map_count` e il log di crash dell'ultima sessione;
[troubleshooting.md](docs/guide/troubleshooting.md#schede-health) elenca ogni
riquadro.

*Find the mod behind a problem* ripete esecuzioni di prova con metà dei sospetti
alla volta, quindi 200 sospetti richiedono circa 8 esecuzioni
([usage.md](docs/guide/usage.md#trovare-la-mod-dietro-un-problema)).
`eidos check <instance> [--json]` esegue i controlli che non richiedono la finestra
ed esce con 1 quando trova un problema. *Copy report* copia un rapporto con la tua
cartella home scritta come `~` e il tuo nome utente come `<user>`, e *Save tree*
nella scheda Data scrive l'albero Data unito con la provenienza di ogni file, reso
anonimo allo stesso modo.

## Giochi supportati

| Gioco | Stato | Note |
|---|---|---|
| Skyrim Special Edition e Anniversary Edition | giocato ogni giorno | SKSE, preloader, Creation Club, LOOT |
| Fallout 4 | collegato da un capo all'altro, cerca collaudatori | F4SE sostituito automaticamente, invalidazione degli archivi, ordine di caricamento con asterisco, LOOT, salvataggi `.fos` ([guide/fallout4.md](docs/guide/fallout4.md)) |
| Skyrim LE, Skyrim VR, Enderal SE, Fallout 4 VR, Starfield | collegato, cerca collaudatori | |
| Fallout 3, Fallout NV, Oblivion, Morrowind | collegato, cerca collaudatori | il gioco ordina i plugin per data dei file; Eidos imposta le date solo dentro il mount, un ordine per profilo |
| Stellar Blade | collegato, cerca collaudatori | mod Unreal `.pak` in `~mods` |
| Stardew Valley | collegato, cerca collaudatori | mod SMAPI, con SMAPI installato a parte; solo la versione Windows sotto Proton |
| 7 Days to Die | collegato, cerca collaudatori | cartelle `Mods/` accanto al gioco |
| Crimson Desert | collegato, cerca collaudatori | solo mod di codice (ASI, ReShade, DLL di loader in `bin64`); le mod di dati PAZ non sono supportate |

Un gioco è un solo file TOML, e il tuo può andare in `~/.config/Colony/Eidos/games/`
senza ricompilare
([internals/adding-games.md](../../../docs/internals/adding-games.md), in inglese).

## Installazione

Ti servono:

- Linux x86_64. I binari di rilascio richiedono glibc 2.39 o più recente.
- FUSE 3: `fusermount3` nel tuo `PATH` e un `/dev/fuse` che il tuo utente può
  aprire.
- Un binario di 7-Zip (`7z`, `7zz` o `7za`) per gli archivi delle mod.
- Un gioco Proton che il suo store ha avviato almeno una volta, così il suo
  prefisso Wine esiste. Eidos rileva la copia Steam di ogni gioco elencato in
  [Giochi supportati](#giochi-supportati). Rileva anche le copie GOG ed Epic di
  Skyrim SE, le copie Epic di Fallout 3 e Fallout: New Vegas, e la copia GOG di
  Stardew Valley, che girano tramite Heroic o Legendary.
- Gli spazi dei nomi utente non privilegiati. Quando un'impostazione del kernel li
  blocca (`kernel.unprivileged_userns_clone=0`, `user.max_user_namespaces=0`, o
  `kernel.apparmor_restrict_unprivileged_userns=1` di AppArmor), l'errore di avvio
  la nomina e indica il comando `sudo sysctl` che la cambia.

Poi:

1. Installa Eidos da Colony, oppure scarica `eidos-linux-bundle.tar.gz`
   dall'[ultimo rilascio](https://github.com/Project-Colony/Eidos/releases/latest),
   estrailo ed esegui `./install.sh` (vedi
   [Download diretto del binario](#download-diretto-del-binario)).
2. In Steam, fai clic destro sul gioco, apri Proprietà e imposta le sue Opzioni di
   avvio sul percorso assoluto di Eidos seguito da `%command%`, come nella tabella
   qui sotto.
3. Premi Gioca. Eidos si apre sull'istanza di quel gioco. Installa le mod, ordina
   con LOOT, poi premi *Run* per avviare il gioco attraverso la vista unita.

| Configurazione | Opzione di avvio o wrapper | Guida |
|---|---|---|
| Colony | `~/.local/share/Colony/apps/Eidos/eidos-linux %command%` | [Tramite Colony](docs/guide/install.md#tramite-colony) |
| Pacchetto di rilascio | `~/.local/bin/eidos-gui %command%`, oppure `/usr/local/bin/eidos-gui %command%` dopo `./install.sh --system` | [Un pacchetto di rilascio](docs/guide/install.md#un-pacchetto-di-rilascio) |
| Pacchetto Arch | `/usr/bin/eidos-gui %command%` | [Arch](docs/guide/install.md#arch) |
| Compilazione dai sorgenti con `just install` | `~/.local/bin/eidos-gui %command%` | [Dai sorgenti](docs/guide/install.md#dai-sorgenti) |
| Heroic, per le copie GOG ed Epic qui sopra | Nelle impostazioni del gioco in Heroic, un wrapper con il percorso assoluto di `eidos-gui` (o `eidos-linux`) come eseguibile e nessun argomento | [Avviare il gioco](docs/guide/usage.md#avviare-il-gioco) |
| Legendary da solo | `wrapper =` e il percorso assoluto di `eidos-gui` (o `eidos-linux`) nella sezione `[<app>]` del gioco in `~/.config/legendary/config.ini`, o in `[default]` | [Avviare il gioco](docs/guide/usage.md#avviare-il-gioco) |

### Tramite Colony (consigliato)

Cerca Eidos in [Colony](https://github.com/Project-Colony/Colony) e installalo. Gli
aggiornamenti arrivano attraverso il launcher. Colony installa un solo file,
`eidos-linux`: la finestra, e anche la riga di comando `eidos` quando viene
richiamato attraverso un link chiamato `eidos`. Quel file non contiene né il
programma ausiliario per l'anteprima dei modelli NIF né i runtime Microsoft del
pacchetto di rilascio. Senza il programma ausiliario il pannello di anteprima
mostra un avviso e tutto il resto funziona, ed Eidos scarica un runtime da
Microsoft quando installi i prerequisiti di uno strumento.
[install.md](docs/guide/install.md#tramite-colony) spiega il link `eidos` e il
gestore dei download di Nexus.

### Arch Linux

Eidos non è nell'AUR. Da un clone di questo repository, il PKGBUILD compila il
`main` attuale come pacchetto `eidos-git`:

```bash
cd packaging && makepkg -si
```

Installa `eidos`, `eidos-gui`, `eidos-nif-preview`, `eidos-fuse` ed `eidos-launch`
in `/usr/bin`, con un gestore `nxm://` per tutto il sistema, una voce desktop e le
icone, e dipende da `fuse3`, `7zip` e `xdg-utils`. Non include la cartella
`runtimes/`, quindi i runtime Microsoft vengono scaricati quando uno strumento ne ha
bisogno. Per aggiornare, esegui di nuovo `makepkg -si`.

### Download diretto del binario

Scarica un file dall'[ultimo rilascio](https://github.com/Project-Colony/Eidos/releases/latest):

| File | Cos'è |
|---|---|
| `eidos-linux` | l'intero programma in un solo file, come lo installa Colony |
| `eidos-linux-bundle.tar.gz` | `eidos`, `eidos-gui`, il programma ausiliario per l'anteprima NIF, gli installatori di Visual C++ 2015-2022 e .NET 8 Desktop Runtime e il runtime .NET 10, le icone, gli avvisi di licenza e un installatore che registra la voce desktop e il gestore dei download di Nexus |

Verifica prima il download, come mostra la
[Politica di firma del codice](#politica-di-firma-del-codice), poi:

```bash
tar xzf eidos-linux-bundle.tar.gz
cd eidos-linux-bundle
./install.sh
```

L'installatore mette i binari in `~/.local/bin` senza sudo e copia la cartella
`runtimes/` del pacchetto in `~/.local/share/Colony/Eidos/runtimes`. Le sue opzioni
(`--system`, `--bindir DIR`, `--from DIR`, e `--cap` per il passthrough FUSE
sperimentale) sono in [install.md](docs/guide/install.md#un-pacchetto-di-rilascio).

Eidos non si aggiorna da solo. Per aggiornare, esegui `install.sh` del nuovo
pacchetto ([Aggiornamenti](docs/guide/install.md#aggiornamenti) indica le altre
strade). Quando esce un rilascio più recente, dopo Help nella barra dei menu
compare un link alle sue note di rilascio; la riga Controllo dei rilasci in
[Privacy](#privacy) dice quando Eidos controlla.

### Compilare dai sorgenti

```bash
git clone https://github.com/Project-Colony/Eidos && cd Eidos
just build
just install
```

Richiede Rust 1.100 o più recente, più `just`, CMake 3.20+ e un compilatore C++17
per il programma ausiliario dell'anteprima NIF. `just build` usa il profilo
release, con una sola unità di codegen e LTO completo (fat), e
`just profile=dev build` compila più in fretta.
[install.md](docs/guide/install.md#dai-sorgenti) riporta i tempi di compilazione,
le dimensioni dei binari e i comandi senza `just`.

### Opzioni di avvio Steam

Eidos gira come comando di avvio del gioco, ed è così che monta prima che il gioco
parta. Alla maggior parte delle configurazioni basta questa riga:

```
~/.local/bin/eidos-gui %command%
```

> [!IMPORTANT]
> Steam non legge il tuo `PATH`. Scrivi il percorso assoluto della tua
> installazione, come lo indica la tabella in [Installazione](#installazione). Da
> Colony è `~/.local/share/Colony/apps/Eidos/eidos-linux`.

Se apri Eidos da te invece di premere Gioca, *Run* passa il gioco al suo store:
esegue `steam -applaunch <appid>`, apre un link `heroic://launch`, o esegue
`legendary launch <app>`. Lo store applica allora l'opzione di avvio o il wrapper e
avvia di nuovo Eidos, e tu premi *Run* in quella finestra. Quando manca
l'impostazione dello store, *Run* non avvia nulla e mostra quale impostazione
aggiungere. Con *Start the game at once when a store opens Eidos* (Preferences,
disattivato per impostazione predefinita), Eidos esegue i controlli di Diagnostics
e avvia il gioco senza mostrare la sua finestra quando nulla richiede attenzione.

Le variabili d'ambiente vanno davanti a quella riga. Puoi combinarle.

| Per avere | Metti davanti alla riga |
|---|---|
| DLSS con Community Shaders | `PROTON_ENABLE_NVAPI=1`. Senza di essa DLSS non parte e non compare alcun errore; la lista completa è in [guide/graphics.md](docs/guide/graphics.md) |
| un contatore di FPS sullo schermo | `DXVK_HUD=fps` |
| interpolazione dei fotogrammi a livello di driver senza mod (RTX 40/50) | `NVPRESENT_ENABLE_SMOOTH_MOTION=1`, mai insieme alla generazione di fotogrammi di Community Shaders |
| log dettagliati per una segnalazione di bug | `EIDOS_LOG=debug` (i log di sessione finiscono in `~/.local/share/Colony/Eidos/logs/`) |
| questo avvio fissato a una sola istanza portatile | `EIDOS_INSTANCE=/path/to/folder`. Senza di essa Eidos apre l'istanza che hai usato per ultima |
| la finestra per un solo avvio mentre *Start the game at once* è attivo | `EIDOS_WINDOW=1` |

Per Community Shaders con DLSS e generazione di fotogrammi, la riga diventa:

```
PROTON_ENABLE_NVAPI=1 ~/.local/bin/eidos-gui %command%
```

Le stesse variabili possono andare invece nelle variabili di avvio di un profilo,
che le tengono per profilo e le applicano anche alle esecuzioni degli strumenti
([usage.md](docs/guide/usage.md#variabili-e-wrapper-per-profilo)). Gli
interruttori di debug del mount (`EIDOS_FUSE_STATS`, `EIDOS_FUSE_THREADS`,
`EIDOS_FUSE_TRACE`, e le levette di bisezione della cache e dell'indice) sono in
[troubleshooting.md](docs/guide/troubleshooting.md#diagnosticare-il-vfs), e
[Perché il passthrough è disattivato per impostazione predefinita](docs/guide/troubleshooting.md#perché-il-passthrough-è-disattivato-per-impostazione-predefinita)
tratta `EIDOS_FUSE_PASSTHROUGH`.

## Documentazione

Tutto è in [docs/](docs/), con un indice ordinato per chi legge in
[docs/README.md](docs/README.md). Le pagine che servono alla maggior parte delle
persone:

| Documento | Di cosa tratta |
|---|---|
| [guide/install.md](docs/guide/install.md) | portare Eidos sulla tua macchina e puntarci Steam |
| [guide/usage.md](docs/guide/usage.md) | la CLI e la GUI, da un capo all'altro |
| [guide/tools.md](docs/guide/tools.md) | xEdit, BodySlide, DynDOLOD: come aggiungerli, e i runtime che il loro nome seleziona |
| [guide/fallout4.md](docs/guide/fallout4.md) | Fallout 4: perché non serve alcun trucco all'avvio, i rami di versione, il crash dei detriti delle armi su NVIDIA |
| [guide/graphics.md](docs/guide/graphics.md) | Community Shaders, DLSS e generazione di fotogrammi: l'opzione di avvio, e le impostazioni che li bloccano senza un errore |
| [guide/troubleshooting.md](docs/guide/troubleshooting.md) | quando qualcosa non va: interruttori, contatori, problemi noti |

[SECURITY.md](../../../SECURITY.md) (in inglese) contiene la politica di sicurezza
e spiega come segnalare una vulnerabilità.

## Traduzioni

Le pagine che servono a un giocatore sono tradotte in 15 lingue. L'inglese è il
riferimento: quando una traduzione è in disaccordo con esso, ha ragione il file
inglese.

[Français](../fr/README.md) | [Русский](../ru/README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | [Português (BR)](../pt-BR/README.md) | [简体中文](../zh-CN/README.md) | [Polski](../pl/README.md) | [Italiano](README.md) | [Українська](../uk/README.md) | [日本語](../ja/README.md) | [繁體中文](../zh-TW/README.md) | [Čeština](../cs/README.md) | [한국어](../ko/README.md) | [Türkçe](../tr/README.md) | [Nederlands](../nl/README.md)

Tutto il resto è in inglese: `docs/internals/`, `docs/project/`, `CHANGELOG.md` e
`SECURITY.md`. Ogni traduzione porta l'hash del file inglese da cui è stata fatta,
e la CI fallisce finché una traduzione non aggiornata non viene aggiornata e
ristampata ([internals/contributing.md](../../../docs/internals/contributing.md#build-and-test), in inglese).

## Politica di firma del codice

Ogni file di rilascio è firmato dall'organizzazione Project Colony nella CI, mai
sulla macchina di uno sviluppatore. Accanto a ogni file, nella pagina del rilascio:

| File | Cos'è |
|---|---|
| `<asset>.sig` | una firma ed25519 del file, fatta con la chiave di rilascio dell'organizzazione |
| `<asset>.meta` | tre righe che legano il file al suo nome, al suo sha256 e alla versione del rilascio |
| `<asset>.meta.sig` | una firma ed25519 del `.meta` |

La chiave privata è un segreto dell'organizzazione, usato solo dal
[workflow sign-and-publish](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/.github/workflows/sign-and-publish.yml)
condiviso, in un job che non compila niente; i job che compilano Eidos non la
vedono mai. Colony verifica tutti e tre i file prima di installare o aggiornare
Eidos, e rifiuta un rilascio più vecchio di quello installato. Per verificare un
download da te con OpenSSL 3 (gli stessi comandi valgono per ogni file):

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

Come i rilasci vengono compilati, firmati e pubblicati:
[design/releases.md](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/design/releases.md#5-signing).

## Privacy

Eidos non invia telemetria, né statistiche d'uso, né rapporti sui crash. Si collega solo
ai server di questa tabella, e solo per l'azione indicata. Offline mode (Preferences,
Nexus) blocca ogni connessione a Nexus e il controllo giornaliero dei rilasci.

| Dati | Conservati o inviati | Dove, e perché |
|---|---|---|
| Preferenze, lista delle istanze, definizioni di giochi e manifesti delle estensioni | conservati | `~/.config/Colony/Eidos/` |
| Istanze, runtime degli strumenti, log di sessione | conservati | `~/.local/share/Colony/Eidos/`, o la cartella che hai scelto per un'istanza portatile |
| Masterlist di LOOT | conservati | `~/.cache/Colony/Eidos/loot/` |
| Controllo dei rilasci | inviati | All'avvio, al massimo una volta al giorno, una richiesta a `api.github.com/repos/Project-Colony/Eidos/releases/latest`. Eidos legge solo il tag del rilascio e non scarica nulla. È attivo per impostazione predefinita e si disattiva in Preferences, e viene saltato in Offline mode e per una copia installata sotto `/usr` fuori da `/usr/local`, che un gestore di pacchetti aggiorna. [Informativa sulla privacy di GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Accesso a Nexus | inviati | L'accesso apre `users.nexusmods.com` nel tuo browser, che restituisce il risultato a un listener che Eidos apre su `127.0.0.1` solo per quell'accesso. Eidos lo scambia poi con dei token su `users.nexusmods.com/oauth/token` e recupera le chiavi pubbliche con cui Nexus li firma. [Informativa sulla privacy di Nexus Mods](https://help.nexusmods.com/article/20-privacy-policy) |
| Credenziali Nexus | conservati | I token di accesso e di rinnovo, in `~/.config/Colony/Eidos/nexus.ini` con modalità 0600. Una riga `api_key=` scritta lì da un Eidos più vecchio viene conservata ma mai letta. Puoi eliminarla. |
| Richieste a Nexus | inviati | `api.nexusmods.com`, quando usi una funzione di Nexus: il nome del tuo account e lo stato premium, i dettagli di mod e file, i controlli degli aggiornamenti, le collezioni e i link di download. Le tue approvazioni e le mod seguite vengono lette a ogni controllo degli aggiornamenti e scritte quando premi Endorse o Track. I requisiti delle mod, le descrizioni e i changelog, e la ricerca delle collezioni, vanno a `api.nexusmods.com/v2/graphql`. Ogni richiesta porta il tuo token di accesso e indica Eidos e la sua versione. |
| Download da Nexus | inviati | I file che chiedi, dall'host CDN di Nexus indicato dal link di download, salvati nella cartella dei download dell'istanza con un `.meta` in formato MO2 accanto a ciascuno. |
| Link `nxm://` | conservati | `eidos nxm --register`, che `install.sh` esegue per te, scrive `~/.local/share/applications/eidos-nxm.desktop` e lo rende il gestore di `nxm://` tramite `xdg-mime`, così il pulsante Mod Manager Download del sito passa il suo link a Eidos. Il pacchetto Arch installa la stessa voce per tutto il sistema. |
| Masterlist di LOOT | inviati | `raw.githubusercontent.com/loot/...`, al primo ordinamento LOOT di un gioco e ogni volta che chiedi un aggiornamento. Non viene inviato niente di tuo. [Informativa sulla privacy di GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Runtime degli strumenti | inviati | Solo quando installi i prerequisiti di uno strumento, e solo per ciò che il pacchetto di rilascio non includeva (il file singolo `eidos-linux` e una build dai sorgenti non includono nulla): il runtime .NET 10 da `builds.dotnet.microsoft.com` e gli installatori di Visual C++ e .NET 8 da `download.visualstudio.microsoft.com`, ciascuno rifiutato se non corrisponde allo SHA-256 integrato in Eidos; l'SDK .NET 10, sempre da `builds.dotnet.microsoft.com` e verificato allo stesso modo; e `winetricks` per gli altri prerequisiti (.NET Framework 4.8, XACT, .NET 6 e 7), che scarica ciò che installa da Microsoft e dagli altri host che winetricks usa. [Informativa sulla privacy di Microsoft](https://www.microsoft.com/en-us/privacy/privacystatement) |
| Log di sessione | conservati | `~/.local/share/Colony/Eidos/logs/`, modalità 0600: dieci sessioni per istanza, eliminate dopo 30 giorni. La tua cartella home è scritta come `~` e il tuo nome utente come `<user>`, così un log può essere incollato in una segnalazione così com'è. Non lasciano mai la tua macchina a meno che tu non li invii. |
| Record delle esecuzioni | conservati | `<instance>/logs/sessions/`: per ogni esecuzione di gioco o di strumento, il profilo, le mod attive con le loro versioni e i loro id di file Nexus, l'ordine dei plugin, un checksum di ogni INI del profilo, le versioni del gioco e di Eidos, il codice di uscita e i salvataggi che l'esecuzione ha creato. Vengono tenuti i 50 più recenti, li legge `eidos sessions`, e `eidos pack` li lascia fuori. Restano sulla tua macchina. |
| Rapporti sugli aggiornamenti | conservati | `<instance>/logs/updates/<mod>.json`: ciò che l'ultimo aggiornamento o Replace ha cambiato nella cartella di quella mod. `eidos pack` li lascia fuori. |
| Collegamenti | conservati | `install.sh` scrive `eidos.desktop` e le sue icone sotto `~/.local/share`; un collegamento a uno strumento o a un profilo che crei va in `~/.local/share/applications`. |
| Notifiche desktop | nessuno dei due | Disattivate per impostazione predefinita. Quando sono attive, vanno al servizio di notifiche del tuo desktop tramite D-Bus (`org.freedesktop.Notifications`) e nominano il lavoro che è finito. |
| Link che apri | nessuno dei due | Le pagine delle mod e gli altri link si aprono nel tuo browser tramite `xdg-open`. |
| Estensioni | nessuno dei due | Le [estensioni](docs/guide/extensions.md) che installi girano come programmi propri sulla tua macchina. Questa tabella non copre ciò che fanno. |

## Licenza

Il codice originale di Eidos è sotto licenza GPL-3.0-or-later; vedi
[LICENSE](../../../LICENSE). Queste parti sono sotto GPL-3.0 senza l'opzione "or later":

- le traduzioni degli script OMOD in `eidos-install`; vedi i loro
  [crediti degli autori originali](../../../crates/eidos-install/src/install/omod/known_handlers/UPSTREAM.md);
- il programma ausiliario `eidos-nif-preview`, costruito sulla libreria nifly inclusa nel
  repository; vedi le
  [licenze e i crediti dei suoi componenti](../../../crates/eidos-nif-preview/UPSTREAM.md);
- i crate `esplugin` e `libloadorder` a cui si collega il codice dell'ordine di
  caricamento, che dichiarano `GPL-3.0`.

Gli altri crate Rust nei binari mantengono le proprie licenze (MIT, Apache-2.0, BSD e
simili). Il pacchetto di rilascio porta i loro avvisi in `licenses/crates/`, con un
indice di ogni crate e della sua licenza.

I binari incorporano anche otto DLL redistribuibili di DirectX distribuite da
Microsoft stessa (`d3dcompiler_47`, `d3dcompiler_43`, `d3dx9_43` e `d3dx11_43`, a
32 e 64 bit), conservate compresse con gzip (7,9 MB invece di 17,9 MB). Eidos le
decomprime nel prefisso del gioco quando una mod o uno strumento ne ha bisogno.
Restano sotto i termini di redistribuzione di Microsoft; vedi la loro
[provenienza](../../../crates/eidos-gamefeatures/assets/PROVENANCE.md).

Il pacchetto di rilascio porta anche, sotto `runtimes/`, gli installatori di Visual C++
2015-2022, l'installatore del .NET 8 Desktop Runtime e lo zip del runtime .NET 10, così
come li pubblica Microsoft. I loro termini sono in `licenses/microsoft-runtimes/`
(`vc_redist.txt`, `dotnet.txt`).

### Crediti

- [ModOrganizer2](https://github.com/ModOrganizer2/modorganizer) e
  [usvfs](https://github.com/ModOrganizer2/usvfs): Eidos segue il loro
  comportamento, e la sua compatibilità con MO2 è stata verificata sul loro codice
  sorgente
- [LOOT](https://loot.github.io/): il motore di ordinamento, tramite libloot
- [Fluorine-Manager](https://github.com/SulfurNitride/Fluorine-Manager),
  [Limo](https://github.com/limo-app/limo) e gli altri gestori per Linux:
  [project/landscape.md](../../../docs/project/landscape.md) (in inglese) confronta
  Eidos con ciascuno di loro
