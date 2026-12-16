<!-- eidos-i18n: source=README.md sha=38e5a9b2ca920843d915c64d86cd6b89d8719221 -->

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/brand/png/eidos-logo-1024.png">
  <img src="../../../assets/brand/png/eidos-logo-light-1024.png" alt="Logo Eidosa: litera E z przerwanymi kreskami obok pustego rombu" width="280">
</picture>

# Eidos

Natywny linuksowy menedżer modów, który działa jak Mod Organizer 2
i nigdy nie zapisuje niczego w folderze gry.

[![Latest release](https://img.shields.io/github/v/release/Project-Colony/Eidos?label=release&color=801f2c)](https://github.com/Project-Colony/Eidos/releases/latest)
[![CI](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-801f2c)](../../../LICENSE)
[![Platform: Linux](https://img.shields.io/badge/platform-linux-801f2c)](#instalacja)
[![Colony app: system](https://img.shields.io/badge/Colony-system-801f2c)](https://github.com/Project-Colony/Colony)

[Instalacja](#instalacja) | [Opcje uruchamiania Steam](#opcje-uruchamiania-steam) | [Obsługiwane gry](#obsługiwane-gry) | [Dokumentacja](docs/README.md) | [Tłumaczenia](#tłumaczenia) | [Prywatność](#prywatność) | [Wydania](https://github.com/Project-Colony/Eidos/releases)

</div>

Pod Linuksem Mod Organizer 2 działa w Wine. Limo zapisuje dowiązania w folderze
gry, a Fluorine-Manager montuje widok twoich modów, który widzi każdy program w
systemie. Eidos to natywny program, który przy każdym uruchomieniu buduje scalony
widok twoich modów: montowanie FUSE w przestrzeni nazw montowań, którą widzą tylko
procesy gry. Nic nie jest kopiowane do folderu gry, więc po awarii nie ma czego
sprzątać. Eidos ma definicje gier dla Skyrim, Fallouta, Obliviona, Morrowinda,
Starfielda i Enderala, a także dla Stellar Blade, Stardew Valley, 7 Days to Die i
Crimson Desert.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/screenshots/main-window.png">
  <img src="../../../assets/screenshots/main-window-light.png" alt="Główne okno Eidosa na instancji Skyrim Special Edition. Po lewej: lista modów w kolejności priorytetu, pogrupowana pod kolorowymi separatorami o nazwach Essentials, User Interface i Gameplay, z wierszem Overwrite na dole. Po prawej: karta Plugins z kolejnością wczytywania, indeksem moda każdej wtyczki i przyciskiem Sort with LOOT." width="100%">
</picture>

> [!NOTE]
> Autor codziennie gra w Skyrim SE przez Eidos, z SKSE, preloaderami script
> extendera, Creation Club, kolejnościami wczytywania posortowanymi LOOT-em i
> zapisami na profil. Jak dotąd to jedyna rodzina gier sprawdzona w realnej grze.
> Dziesięć kolejnych gier Bethesdy i cztery inne są podłączone i potrzebują
> testerów (zob. [Obsługiwane gry](#obsługiwane-gry)). Wyniki z tych gier zgłaszaj
> w [issue trackerze](https://github.com/Project-Colony/Eidos/issues).

## Dlaczego Eidos

- Scalony widok żyje w prywatnej przestrzeni nazw montowań, którą widzi tylko
  drzewo procesów gry. Inne programy, także druga gra, widzą prawdziwy folder gry.
  Gdy gra się kończy lub zostaje ubita albo maszynie zabraknie prądu, przestrzeń
  nazw znika razem ze swoimi procesami.
- Każdy profil ma własne `modlist.txt`, `plugins.txt`, `loadorder.txt`, pliki INI
  i zapisy, nad jednym folderem `mods/` wspólnym dla wszystkich profili. Przy
  uruchomieniu pliki wtyczek i folder zapisów profilu są montowane przez bind na
  ścieżkach samej gry, więc zmiana profilu zmienia naraz kolejność wczytywania i
  zapisy.
- Eidos nie instaluje pomocnika setuid ani demona systemowego i nie potrzebuje ani
  `sudo setcap`, ani edycji `/etc/fuse.conf`. Demon FUSE działa jako twój
  użytkownik przez jedno uruchomienie i kończy się razem z grą.
- Przed każdym uruchomieniem Eidos zachowuje migawkę kolejności wczytywania. Jeśli
  awaria uszkodzi `plugins.txt`, karta Diagnostics porównuje go z migawką, a
  *Restore the pre-session order* przywraca starą kolejność. Jeśli gra zostawi
  `plugins.txt` ze wszystkimi wtyczkami wyłączonymi, Eidos zachowuje kolejność
  wczytywania profilu i pokazuje powód.
- *Test run* uruchamia grę z modami profilu, bez modów albo tylko z zaznaczonymi
  włączonymi modami i ich masterami. Zapisy, zmiany INI, stan wtyczek, wynik w
  Overwrite i logi z tego uruchomienia trafiają do `<instance>/test-run/`, a gdy
  gra się kończy, zachowujesz lub odrzucasz każdą grupę. Zapisy poza nimi, na
  przykład do rejestru Wine, nie są przekierowywane
  ([Uruchomienia testowe](docs/guide/usage.md#uruchomienia-testowe)).
- Eidos indeksuje warstwy tylko do odczytu raz przy montowaniu, więc znalezienie
  pliku to jedno wyszukanie w tablicy haszującej zamiast sprawdzania każdego
  folderu moda. Na prawdziwej instancji Skyrim SE granej normalnie skróciło to
  wczytywanie zapisu z około 20 sekund do 6 lub 7, a liczbę skanowań folderów w
  jednej sesji z 5,6 miliona do 335 tysięcy
  ([internals/performance.md](../../../docs/internals/performance.md), po angielsku).

### Jak wypada na tle innych

| | Eidos | MO2 przez Wine | Fluorine-Manager | Limo / deployery dowiązań |
|---|---|---|---|---|
| Menedżer działa natywnie | tak | nie, aplikacja Windows w Wine | tak (port Qt) | tak |
| Folder gry nietknięty | tak, zawsze | tak | tak | nie, zapisywane są w nim dowiązania |
| Scalony widok widoczny dla | tylko gry | tylko gry | całego systemu | nie dotyczy |
| Sprzątanie po awarii | żadne | żadne | odzyskiwanie martwego montowania | ręczne wycofanie |
| Mody root (ENB, preloadery) | tak, natywnie | wymagana wtyczka | wymagana wtyczka | częściowo |
| Wymagane uprawnienia | żadne | żadne | edycja `/etc/fuse.conf` | żadne |

[project/landscape.md](../../../docs/project/landscape.md) (po angielsku) ma
dłuższą tabelę z każdym linuksowym podejściem.

## Działa jak Mod Organizer 2

Główne okno ma dwupanelowy układ MO2. Lista modów po lewej jest w kolejności
priorytetu: mod niżej na liście wygrywa konflikty plików z modami nad nim. Wiersz
Overwrite na dole wygrywa ze wszystkimi. Trzyma pliki, które gra i twoje narzędzia
zapisują przez scalony widok. Prawy panel ma kartę Plugins z kolejnością
wczytywania oraz karty Data, Conflicts, Overwrite, Archives, Saves, Downloads i
Diagnostics. Profile, separatory, kategorie i kreator pierwszego uruchomienia
działają jak w MO2.

Eidos czyta i zapisuje własne pliki MO2, więc konfiguracja z MO2 przechodzi bez
zmian:

- Lista Wabbajack zainstalowana przez CLF3 lub Jackify albo inna instancja MO2
  otwiera się jako przenośna instancja Eidosa. Eidos czyta jej folder `mods/`,
  każdy `profiles/<name>/modlist.txt` i listy wtyczek, a jej `ModOrganizer.ini`
  zostawia.
- Eidos edytuje `meta.ini` moda w miejscu i zachowuje bajt w bajt każdy klucz,
  którego nie zmienia, więc wersja, identyfikator Nexusa, kategoria i polubienie z
  MO2 wracają niezmienione.
- Ukryty plik dostaje przyrostek `.mohidden` z MO2, katalog kategorii to
  `categories.dat` i `nexuscatmap.dat` z MO2, a każde pobranie z Nexusa dostaje
  obok plik `.meta` w formacie MO2.
- *Import from MO2* w menu profilu przejmuje kolejność modów i kolejność
  wczytywania z profilu MO2 (`eidos import <game> <mo2-profile>` w terminalu).
  *Import from ModOrganizer.ini* w oknie Executables dodaje narzędzia listy
  Wabbajack lub instancji MO2 (`eidos tool <game> import-mo2 --write`).
  `eidos export` zapisuje format CSV z MO2.

## Uruchomienie krok po kroku

```mermaid
flowchart TB
    accTitle: Jak działa uruchomienie przez Eidos
    accDescr: Sklep uruchamia eidos-gui, które uruchamia eidos play. eidos play tworzy prywatną przestrzeń nazw montowań, w której jest unia FUSE z Overwrite, modów i folderu Data samej gry, pod ścieżką Data gry. Gra czyta scalony widok, a jej zapisy lądują w Overwrite. Inne programy widzą tylko prawdziwy folder gry, w którym nic nie jest zapisywane.

    STORE["Steam, Heroic lub Legendary<br/>eidos-gui %command% albo wrapper"]
    GUI["eidos-gui<br/>okno, niczego nie montuje"]
    CLI["eidos play<br/>montuje, uruchamia grę, odmontowuje"]

    subgraph NS["Prywatna przestrzeń nazw montowań, jedna na uruchomienie"]
        subgraph STACK["Unia Data, najwyższa warstwa pierwsza"]
            OW["Overwrite<br/>warstwa zapisywalna"]
            MODS["Włączone mody<br/>według priorytetu, wygrywa najwyższy"]
            BASE["Data gry<br/>najniższa warstwa"]
        end
        VIEW["Scalony widok<br/>FUSE, pod ścieżką Data samej gry"]
        GAME["Proton i gra"]
    end

    DISK[("Folder gry na dysku<br/>nigdy niezapisywany")]
    OTHER["Inne programy<br/>menedżer plików, kopie zapasowe, druga gra"]

    STORE --> GUI
    GUI -->|Run| CLI
    CLI -->|tworzy| NS
    OW ~~~ MODS ~~~ BASE
    STACK --> VIEW
    VIEW -->|podawany do| GAME
    GAME -.->|nowe i zmienione pliki| OW
    DISK -.->|montowanie bind| BASE
    OTHER -->|widzą tylko| DISK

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

Bordowe pola to części Eidosa. Overwrite, z miedzianą ramką, to jedyna
zapisywalna warstwa.

1. Sklep uruchamia `eidos-gui` z poleceniem gry: Steam przez opcję uruchamiania
   gry, Heroic lub Legendary przez Eidos ustawiony jako wrapper gry. Nic nie jest
   jeszcze zamontowane.
2. *Run* uruchamia `eidos play`, które tworzy prywatną przestrzeń nazw montowań.
3. Wewnątrz niej `eidos play` montuje przez bind prawdziwy folder Data gry w
   instancji jako najniższą warstwę i montuje scalony widok pod ścieżką Data samej
   gry: włączone mody nad folderem Data w kolejności priorytetu, a na wierzchu
   Overwrite jako jedyną zapisywalną warstwę.
4. Zapisy i pliki wtyczek profilu są montowane przez bind na ścieżkach gry. Druga
   unia obejmuje katalog główny gry, gdy potrzebują tego mody root.
5. Proton i gra startują wewnątrz przestrzeni nazw, z polecenia przekazanego przez
   sklep. Eidos nigdy nie uruchamia gry sam przez Proton. Gdy gra się kończy,
   przestrzeń nazw i jej montowania znikają razem z nią.

[internals/architecture.md](../../../docs/internals/architecture.md) (po
angielsku) wyjaśnia projekt i to, dlaczego używa FUSE.

## Co robi

<table>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/conflicts-pane.png" width="100%" alt="Karta Conflicts: siedem modów w konflikcie z liczbą spornych plików, które wygrywa każdy z nich, potem osiem spornych plików tekstur zaznaczonego moda, Skyrim 202X, każdy oznaczony wins it albo loses to Cathedral Landscapes lub Majestic Mountains, oraz jeden konflikt elementów archiwum z jego zwycięzcą"><br><sub>Conflicts: każdy sporny plik i mod, który go wygrywa</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/executables-dialog.png" width="100%" alt="Okno Executables z zaznaczonym DynDOLOD: jego ścieżka, jego wymagania z trzema bibliotekami DLL dołączonymi do Eidosa i nieznalezionym .NET 10, Capture output into pozostawione na Overwrite oraz przyciski Pin to top, Hide from picker i Desktop shortcut"><br><sub>Executables: wymagania narzędzia i miejsce, do którego trafia jego wynik</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/data-pane.png" width="100%" alt="Karta Data: scalony folder Data jako drzewo, z modem lub Overwrite, który dostarcza każdy folder i plik, oraz przyciskami Reveal, View i Hide w każdym wierszu"><br><sub>Data: scalony widok jako drzewo i mod, z którego pochodzi każdy plik</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/diagnostics-pane.png" width="100%" alt="Karta Diagnostics bez znalezionych problemów: karty dla plików gry z przyciskiem Freeze this version, rozmiaru okna, passthrough FUSE, dziewięciu wtyczek, których limitów rekordów nie dało się sprawdzić, masterów, wygenerowanych plików pozostawionych w Overwrite, wersji Protona z przyciskiem Rebuild prefix, archiwum, którego nie wczytuje żadna wtyczka, oraz ośmiu wczytanych wtyczek script extendera"><br><sub>Diagnostics: co jest sprawdzane przed uruchomieniem i po nim</sub></td>
  </tr>
  <tr>
    <td colspan="2" valign="top"><img src="../../../assets/screenshots/fomod-installer-top.jpg" width="100%" alt="Instalator FOMOD w kroku 1 z 2: wybór tekstur 1K, 2K lub 4K, dwa opcjonalne dodatki, obraz podglądu wybranej opcji i jej opis"><br><sub>Instalator FOMOD z obrazem i opisem opcji</sub></td>
  </tr>
</table>

### Mody i wtyczki

- Eidos instaluje proste archiwa, kreatory FOMOD, paczki BAIN Wrye Basha,
  kontenery OMOD z obsługiwanymi skryptami OBMM oraz wszystko inne przez ręczny
  wybór. Ponowna instalacja lub aktualizacja moda FOMOD otwiera kreator z
  odpowiedziami z jego ostatniej instalacji.
- Mody root (preloadery script extendera, ENB, Engine Fixes) działają bez wtyczki
  Root Builder.
- Kolejność wczytywania ma wbudowane sortowanie LOOT-em, indeksy modów takie, jakie
  wylicza gra, ostrzeżenia o brakujących masterach oraz twoje DLC i zawartość
  Creation Club jako niezarządzane wiersze. Wtyczki, które LOOT oznacza jako
  brudne, są czyszczone przez QuickAutoClean z xEdit do moda `Cleaned plugins`,
  nigdy w miejscu.
- Ctrl+Z i Ctrl+Shift+Z cofają i ponawiają zmiany listy modów i kolejności
  wczytywania. W przypadku zapisów Skyrim i Fallouta 4 wyłączenie lub usunięcie
  moda, którego używa jeden z trzech najnowszych zapisów profilu, najpierw pyta i
  wymienia wtyczki.

Kolumny, filtry i gesty myszy listy modów są opisane w
[usage.md](docs/guide/usage.md#lista-modów), a każda karta okna w części
[Karty](docs/guide/usage.md#karty).

### Instancje i profile

- Instancja jest globalna, trzymana pod `~/.local/share/Colony/Eidos/instances/`,
  albo przenośna: samodzielny folder, który możesz umieścić gdziekolwiek i
  przenosić, jak przenośne instancje MO2. Okno, uruchomienie ze Steama i każde
  polecenie CLI używają ostatnio używanej, a każde polecenie przyjmuje folder
  instancji zamiast identyfikatora gry
  ([usage.md](docs/guide/usage.md#instancje-globalne-i-przenośne)).
- Zapisy należą do profilu. W przypadku zapisów Skyrim i Fallouta 4 Eidos
  porównuje każdy zapis z twoimi obecnymi wtyczkami i daje przycisk, który włącza
  to, czego zapis potrzebuje. Po każdej sesji najnowsze zapisy są kopiowane z
  powrotem do prefiksu dla Steam Cloud.
- Instancja może uruchamiać grę z kopii jej folderu: własnej kopii listy Wabbajack
  albo tej, którą tworzy *Freeze this version*, więc aktualizacja sklepu nie
  zmienia plików, z których działa gra
  ([usage.md](docs/guide/usage.md#pliki-gry-instalacja-ze-sklepu-albo-kopia)).
- Profil może nieść zmienne uruchomieniowe i wrappery dla uruchomień swojej gry i
  narzędzi, a *Backups* trzyma punkty przywracania jego listy modów, kolejności
  wczytywania i plików INI. `eidos sessions` wypisuje zapisane uruchomienia i
  porównuje jedno z bieżącym stanem.
- Eidos 1.18.4 i starsze trzymały pliki w `~/.config/eidos/`,
  `~/.local/share/eidos/` i `~/.local/state/`. Pierwsze uruchomienie nowszej wersji
  przenosi je do folderów Colony wymienionych w części [Prywatność](#prywatność)
  ([internals/paths.md](../../../docs/internals/paths.md#moving-off-the-old-layout), po angielsku).

### Nexus

- Logowanie do Nexusa, w twojej przeglądarce, pozwala Eidosowi przyjmować
  odnośniki Mod Manager Download ze strony, sprawdzać aktualizacje i pokazywać
  autorów. `eidos nxm --register`, które `install.sh` uruchamia za ciebie, ustawia
  Eidosa jako obsługę `nxm://`.
- Aktualizacja podąża za łańcuchem następców ustawionym przez autora na Nexusie i
  zastępuje folder moda nowym plikiem, z propozycją kopii zapasowej starego. Mod
  zachowuje swój priorytet i stan włączenia, a odpowiedzi FOMOD zapisane przy
  instalacji są odtwarzane.
- Kolekcje są instalowane według swoich przepisów, z możliwością wznowienia
  postępu i raportem o krokach, których Eidos nie obsługuje. Na darmowym koncie
  Eidos otwiera po kolei stronę Nexusa każdego brakującego wymaganego pliku, a ty
  naciskasz na niej przycisk pobierania
  ([usage.md](docs/guide/usage.md#instalowanie-kolekcji-nexusa)).
- *Offline mode* (Preferences, Nexus) zatrzymuje dostęp do Nexusa i codzienne
  sprawdzanie wydań.

### Narzędzia

- xEdit, BodySlide, DynDOLOD i inne narzędzia do modowania działają przez scalony
  widok wewnątrz prefiksu Wine gry (prefiksu Protona ze Steama albo tego, który
  założył Heroic). To, co zapisują, ląduje w Overwrite, a *Create mod...*
  przenosi to do nowego moda.
- Dla Skyrim SE Eidos znajduje SSEEdit, SSEEdit QuickAutoClean, PGPatcher,
  Pandora, Nemesis, FNIS, BodySlide, DynDOLOD, TexGen, xLODGen, Synthesis i
  BethINI Pie w folderze gry, wewnątrz moda albo w folderze narzędzi trzymanym obok
  gier, każde z potrzebnymi runtime'ami. Pozostałe gry mają własną listę.
- Nic nie jest pobierane, dopóki nie zainstalujesz wymagań narzędzia. Pakiet
  wydania zawiera instalatory Visual C++ 2015-2022 i .NET 8 Desktop Runtime
  Microsoftu oraz runtime .NET 10. Bez pakietu Eidos pobiera te same pliki od
  Microsoftu i sprawdza każdy z nich względem SHA-256 wbudowanego w Eidosa.

[guide/tools.md](docs/guide/tools.md) opisuje konfigurację, runtime'y i wynik
każdego narzędzia.

### Diagnostics

Zakładka Diagnostics wymienia brakujące mastery, archiwa, których nie wczytuje
żadna wtyczka, dryf listy modów i uszkodzoną kolejność wczytywania, a po
uruchomieniu wtyczki, które log script extendera wymienia jako wczytane. Inne
karty sprawdzają script extender względem wersji gry, opcję uruchamiania Steama,
wersję Protona, `PROTON_ENABLE_NVAPI` dla DLSS, `enblocal.ini`,
`vm.max_map_count` i log awarii z ostatniej sesji;
[troubleshooting.md](docs/guide/troubleshooting.md#karty-health) wymienia każdą
kartę.

*Find the mod behind a problem* powtarza uruchomienia testowe z połową
podejrzanych naraz, więc 200 podejrzanych to około 8 uruchomień
([usage.md](docs/guide/usage.md#szukanie-moda-stojącego-za-problemem)).
`eidos check <instance> [--json]` uruchamia kontrole, które nie potrzebują okna, i
kończy się kodem 1, gdy znajdzie problem. *Copy report* kopiuje raport z twoim
folderem domowym zapisanym jako `~` i nazwą użytkownika jako `<user>`, a
*Save tree* na karcie Data zapisuje scalone drzewo Data ze źródłem każdego pliku,
zredagowane tak samo.

## Obsługiwane gry

| Gra | Stan | Uwagi |
|---|---|---|
| Skyrim Special Edition i Anniversary Edition | grana codziennie | SKSE, preloadery, Creation Club, LOOT |
| Fallout 4 | podłączona od początku do końca, potrzebni testerzy | F4SE podstawiany automatycznie, unieważnianie archiwów, kolejność wczytywania z gwiazdką, LOOT, zapisy `.fos` ([guide/fallout4.md](docs/guide/fallout4.md)) |
| Skyrim LE, Skyrim VR, Enderal SE, Fallout 4 VR, Starfield | podłączone, potrzebni testerzy | |
| Fallout 3, Fallout NV, Oblivion, Morrowind | podłączone, potrzebni testerzy | gra ustala kolejność wtyczek według dat plików; Eidos ustawia daty tylko wewnątrz montowania, jedną kolejność na profil |
| Stellar Blade | podłączona, potrzebni testerzy | mody Unreal `.pak` w `~mods` |
| Stardew Valley | podłączona, potrzebni testerzy | mody SMAPI, z osobno zainstalowanym SMAPI; tylko wersja Windows pod Protonem |
| 7 Days to Die | podłączona, potrzebni testerzy | foldery `Mods/` obok gry |
| Crimson Desert | podłączona, potrzebni testerzy | tylko mody z kodem (ASI, ReShade, biblioteki loadera w `bin64`); mody danych PAZ nieobsługiwane |

Gra to jeden plik TOML, a twoje definicje mogą trafić do
`~/.config/Colony/Eidos/games/` bez przebudowy
([internals/adding-games.md](../../../docs/internals/adding-games.md), po angielsku).

## Instalacja

Potrzebujesz:

- Linuksa x86_64. Pliki wykonywalne z wydań wymagają glibc 2.39 lub nowszej.
- FUSE 3: `fusermount3` w twoim `PATH` i `/dev/fuse`, który twój użytkownik może
  otworzyć.
- Programu 7-Zip (`7z`, `7zz` lub `7za`) do archiwów modów.
- Gry pod Protonem, którą jej sklep uruchomił choć raz, żeby istniał jej prefiks
  Wine. Eidos wykrywa kopię ze Steama każdej gry z części
  [Obsługiwane gry](#obsługiwane-gry). Wykrywa też kopie GOG i Epic Skyrim SE,
  kopie Epic Fallouta 3 i Fallout: New Vegas oraz kopię GOG Stardew Valley, które
  działają przez Heroic lub Legendary.
- Nieuprzywilejowanych przestrzeni nazw użytkownika. Gdy blokuje je ustawienie
  jądra (`kernel.unprivileged_userns_clone=0`, `user.max_user_namespaces=0` albo
  `kernel.apparmor_restrict_unprivileged_userns=1` z AppArmor), błąd uruchomienia
  wskazuje je i podaje polecenie `sudo sysctl`, które je zmienia.

Potem:

1. Zainstaluj Eidos z Colony albo pobierz `eidos-linux-bundle.tar.gz` z
   [najnowszego wydania](https://github.com/Project-Colony/Eidos/releases/latest),
   rozpakuj go i uruchom `./install.sh` (zob.
   [Bezpośrednie pobranie pliku wykonywalnego](#bezpośrednie-pobranie-pliku-wykonywalnego)).
2. W Steamie kliknij grę prawym przyciskiem, otwórz Właściwości i ustaw jej Opcje
   uruchamiania na bezwzględną ścieżkę Eidosa, a po niej `%command%`, jak w tabeli
   poniżej.
3. Naciśnij Graj. Eidos otwiera się na instancji tej gry. Zainstaluj mody,
   posortuj LOOT-em, a potem naciśnij *Run*, żeby uruchomić grę przez scalony
   widok.

| Instalacja | Opcja uruchamiania lub wrapper | Przewodnik |
|---|---|---|
| Colony | `~/.local/share/Colony/apps/Eidos/eidos-linux %command%` | [Przez Colony](docs/guide/install.md#przez-colony) |
| Pakiet wydania | `~/.local/bin/eidos-gui %command%` albo `/usr/local/bin/eidos-gui %command%` po `./install.sh --system` | [Pakiet wydania](docs/guide/install.md#pakiet-wydania) |
| Pakiet Arch | `/usr/bin/eidos-gui %command%` | [Arch](docs/guide/install.md#arch) |
| Kompilacja ze źródeł przez `just install` | `~/.local/bin/eidos-gui %command%` | [Ze źródeł](docs/guide/install.md#ze-źródeł) |
| Heroic, dla kopii GOG i Epic wymienionych wyżej | W ustawieniach gry w Heroic wrapper z bezwzględną ścieżką `eidos-gui` (lub `eidos-linux`) jako plikiem wykonywalnym i bez argumentów | [Uruchamianie gry](docs/guide/usage.md#uruchamianie-gry) |
| Sam Legendary | `wrapper =` i bezwzględna ścieżka `eidos-gui` (lub `eidos-linux`) w sekcji `[<app>]` gry w `~/.config/legendary/config.ini` albo w `[default]` | [Uruchamianie gry](docs/guide/usage.md#uruchamianie-gry) |

### Przez Colony (zalecane)

Wyszukaj Eidos w [Colony](https://github.com/Project-Colony/Colony) i zainstaluj
go. Aktualizacje przychodzą przez launcher. Colony instaluje jeden plik,
`eidos-linux`: okno, a zarazem wiersz poleceń `eidos`, gdy jest wywołany przez
dowiązanie o nazwie `eidos`. Ten plik nie zawiera ani programu pomocniczego
podglądu modeli NIF, ani runtime'ów Microsoftu z pakietu wydania. Bez programu
pomocniczego panel podglądu pokazuje komunikat, a wszystko inne działa, a Eidos
pobiera runtime od Microsoftu, gdy instalujesz wymagania narzędzia.
[install.md](docs/guide/install.md#przez-colony) wyjaśnia dowiązanie `eidos` i
obsługę pobierania z Nexusa.

### Arch Linux

Eidosa nie ma w AUR. Z klonu tego repozytorium PKGBUILD buduje bieżący `main`
jako pakiet `eidos-git`:

```bash
cd packaging && makepkg -si
```

Instaluje `eidos`, `eidos-gui`, `eidos-nif-preview`, `eidos-fuse` i
`eidos-launch` w `/usr/bin`, z obsługą `nxm://` dla całego systemu, wpisem
pulpitu i ikonami, i zależy od `fuse3`, `7zip` i `xdg-utils`. Nie zawiera folderu
`runtimes/`, więc runtime'y Microsoftu są pobierane, gdy potrzebuje ich
narzędzie. Żeby zaktualizować, uruchom ponownie `makepkg -si`.

### Bezpośrednie pobranie pliku wykonywalnego

Pobierz plik z
[najnowszego wydania](https://github.com/Project-Colony/Eidos/releases/latest):

| Plik | Co to jest |
|---|---|
| `eidos-linux` | cały program w jednym pliku, tak jak instaluje go Colony |
| `eidos-linux-bundle.tar.gz` | `eidos`, `eidos-gui`, program pomocniczy podglądu NIF, instalatory Visual C++ 2015-2022 i .NET 8 Desktop Runtime oraz runtime .NET 10, ikony, noty licencyjne i instalator, który rejestruje wpis pulpitu i obsługę pobierania z Nexusa |

Najpierw sprawdź pobrany plik, jak pokazuje
[Polityka podpisywania kodu](#polityka-podpisywania-kodu), a potem:

```bash
tar xzf eidos-linux-bundle.tar.gz
cd eidos-linux-bundle
./install.sh
```

Instalator umieszcza pliki wykonywalne w `~/.local/bin` bez sudo i kopiuje
`runtimes/` z pakietu do `~/.local/share/Colony/Eidos/runtimes`. Jego opcje
(`--system`, `--bindir DIR`, `--from DIR` i `--cap` dla eksperymentalnego
passthrough FUSE) opisuje [install.md](docs/guide/install.md#pakiet-wydania).

Eidos nie aktualizuje się sam. Żeby zaktualizować, uruchom `install.sh` z nowego
pakietu ([Aktualizacje](docs/guide/install.md#aktualizacje) podaje inne sposoby).
Gdy wyjdzie nowsze wydanie, po Help na pasku menu pojawia się odnośnik do jego
notatek wydania; wiersz Sprawdzanie wydań w części [Prywatność](#prywatność)
mówi, kiedy Eidos sprawdza.

### Budowanie ze źródeł

```bash
git clone https://github.com/Project-Colony/Eidos && cd Eidos
just build
just install
```

Wymaga Rusta 1.100 lub nowszego, a także `just`, CMake 3.20+ i kompilatora C++17
dla programu pomocniczego podglądu NIF. `just build` używa profilu release, z
jedną jednostką generowania kodu i pełnym (fat) LTO, a `just profile=dev build`
kompiluje szybciej. [install.md](docs/guide/install.md#ze-źródeł) podaje czasy
kompilacji, rozmiary plików wykonywalnych i polecenia bez `just`.

### Opcje uruchamiania Steam

Eidos działa jako polecenie uruchamiające grę i dzięki temu montuje się, zanim gra
wystartuje. Większości konfiguracji wystarcza ta linia:

```
~/.local/bin/eidos-gui %command%
```

> [!IMPORTANT]
> Steam nie czyta twojej zmiennej `PATH`. Wpisz bezwzględną ścieżkę swojej
> instalacji, tak jak podaje ją tabela w części [Instalacja](#instalacja). Przy
> instalacji z Colony to `~/.local/share/Colony/apps/Eidos/eidos-linux`.

Jeśli otwierasz Eidos sam, zamiast nacisnąć Graj, *Run* przekazuje grę jej
sklepowi: uruchamia `steam -applaunch <appid>`, otwiera odnośnik
`heroic://launch` albo uruchamia `legendary launch <app>`. Sklep stosuje wtedy
opcję uruchamiania lub wrapper i uruchamia Eidos ponownie, a ty naciskasz *Run* w
tamtym oknie. Gdy brakuje ustawienia sklepu, *Run* niczego nie uruchamia i
pokazuje, które ustawienie dodać. Przy
*Start the game at once when a store opens Eidos* (Preferences, domyślnie
wyłączone) Eidos uruchamia kontrole Diagnostics i startuje grę bez pokazywania
okna, gdy nic nie wymaga uwagi.

Zmienne środowiskowe wpisuje się przed tą linią. Można je łączyć.

| Aby uzyskać | Wstaw przed linią |
|---|---|
| DLSS z Community Shaders | `PROTON_ENABLE_NVAPI=1`. Bez niej DLSS nie startuje i nie pojawia się żaden błąd; pełna lista kontrolna jest w [guide/graphics.md](docs/guide/graphics.md) |
| licznik FPS na ekranie | `DXVK_HUD=fps` |
| interpolację klatek na poziomie sterownika bez modów (RTX 40/50) | `NVPRESENT_ENABLE_SMOOTH_MOTION=1`, nigdy razem z własną generacją klatek Community Shaders |
| szczegółowe logi do zgłoszenia błędu | `EIDOS_LOG=debug` (logi sesji lądują w `~/.local/share/Colony/Eidos/logs/`) |
| to uruchomienie przypięte do jednej instancji przenośnej | `EIDOS_INSTANCE=/path/to/folder`. Bez niej Eidos otwiera ostatnio używaną instancję |
| okno na jedno uruchomienie przy włączonym *Start the game at once* | `EIDOS_WINDOW=1` |

Dla Community Shaders z DLSS i generacją klatek linia wygląda tak:

```
PROTON_ENABLE_NVAPI=1 ~/.local/bin/eidos-gui %command%
```

Te same zmienne mogą zamiast tego trafić do zmiennych uruchomieniowych profilu, co
trzyma je per profil i stosuje też do uruchomień narzędzi
([usage.md](docs/guide/usage.md#zmienne-i-wrappery-per-profil)). Przełączniki
debugowania montowania (`EIDOS_FUSE_STATS`, `EIDOS_FUSE_THREADS`,
`EIDOS_FUSE_TRACE` oraz przełączniki bisekcji cache'u i indeksu) są w
[troubleshooting.md](docs/guide/troubleshooting.md#diagnozowanie-vfs), a
[Dlaczego passthrough jest domyślnie wyłączony](docs/guide/troubleshooting.md#dlaczego-passthrough-jest-domyślnie-wyłączony)
omawia `EIDOS_FUSE_PASSTHROUGH`.

## Dokumentacja

Wszystko jest w [docs/](docs/), z indeksem ułożonym według tego, kto czyta, w
[docs/README.md](docs/README.md). Strony, których potrzebuje większość osób:

| Dokument | Czego dotyczy |
|---|---|
| [guide/install.md](docs/guide/install.md) | instalacja Eidosa i skierowanie na niego Steama |
| [guide/usage.md](docs/guide/usage.md) | CLI i GUI, od początku do końca |
| [guide/tools.md](docs/guide/tools.md) | xEdit, BodySlide, DynDOLOD: dodawanie ich i runtime'y, które wybiera ich nazwa |
| [guide/fallout4.md](docs/guide/fallout4.md) | Fallout 4: dlaczego nie potrzebuje sztuczek przy uruchamianiu, gałęzie wersji, awaria z odłamkami broni na kartach NVIDIA |
| [guide/graphics.md](docs/guide/graphics.md) | Community Shaders, DLSS i generacja klatek: opcja uruchamiania i ustawienia, które je blokują bez żadnego błędu |
| [guide/troubleshooting.md](docs/guide/troubleshooting.md) | gdy coś wygląda źle: przełączniki, liczniki, znane problemy |

[SECURITY.md](../../../SECURITY.md) (po angielsku) zawiera politykę
bezpieczeństwa i opis zgłaszania podatności.

## Tłumaczenia

Strony, których potrzebuje gracz, są przetłumaczone na 15 języków. Angielski jest
wersją wzorcową: gdy tłumaczenie się z nim nie zgadza, rację ma plik angielski.

[Français](../fr/README.md) | [Русский](../ru/README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | [Português (BR)](../pt-BR/README.md) | [简体中文](../zh-CN/README.md) | [Polski](README.md) | [Italiano](../it/README.md) | [Українська](../uk/README.md) | [日本語](../ja/README.md) | [繁體中文](../zh-TW/README.md) | [Čeština](../cs/README.md) | [한국어](../ko/README.md) | [Türkçe](../tr/README.md) | [Nederlands](../nl/README.md)

Cała reszta jest po angielsku: `docs/internals/`, `docs/project/`, `CHANGELOG.md`
i `SECURITY.md`. Każde tłumaczenie niesie skrót pliku angielskiego, z którego
powstało, a CI zawodzi, dopóki nieaktualne tłumaczenie nie zostanie
zaktualizowane i ponownie ostemplowane
([internals/contributing.md](../../../docs/internals/contributing.md#build-and-test), po angielsku).

## Polityka podpisywania kodu

Każdy plik wydania jest podpisywany przez organizację Project Colony w CI,
nigdy na komputerze programisty. Obok każdego pliku na stronie wydania:

| Plik | Co to jest |
|---|---|
| `<asset>.sig` | podpis ed25519 pliku, złożony kluczem wydań organizacji |
| `<asset>.meta` | trzy linie wiążące plik z jego nazwą, jego sha256 i wersją wydania |
| `<asset>.meta.sig` | podpis ed25519 pliku `.meta` |

Klucz prywatny jest sekretem organizacji, używanym wyłącznie przez wspólny
[workflow sign-and-publish](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/.github/workflows/sign-and-publish.yml)
w zadaniu, które niczego nie buduje; zadania kompilujące Eidosa nigdy go nie
widzą. Colony sprawdza wszystkie trzy pliki, zanim zainstaluje lub zaktualizuje
Eidosa, i odrzuca wydanie starsze niż zainstalowane. Aby samodzielnie sprawdzić
pobrany plik za pomocą OpenSSL 3 (te same polecenia działają dla każdego
pliku):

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

Jak wydania są budowane, podpisywane i publikowane:
[design/releases.md](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/design/releases.md#5-signing)
(po angielsku).

## Prywatność

Eidos nie wysyła żadnej telemetrii, żadnych danych analitycznych ani raportów
o awariach. Łączy się tylko z serwerami z tej tabeli i tylko w celu, który tam
podano. Tryb Offline (Preferences, Nexus) zatrzymuje każde połączenie z Nexusem i
codzienne sprawdzanie wydań.

| Dane | Przechowywane czy wysyłane | Gdzie i dlaczego |
|---|---|---|
| Preferencje, lista instancji, definicje gier i manifesty rozszerzeń | przechowywane | `~/.config/Colony/Eidos/` |
| Instancje, runtime'y narzędzi, logi sesji | przechowywane | `~/.local/share/Colony/Eidos/` albo folder wybrany dla instancji przenośnej |
| Masterlisty LOOT | przechowywane | `~/.cache/Colony/Eidos/loot/` |
| Sprawdzanie wydań | wysyłane | Przy starcie, najwyżej raz dziennie, jedno żądanie do `api.github.com/repos/Project-Colony/Eidos/releases/latest`. Eidos czyta tylko tag wydania i niczego nie pobiera. Jest domyślnie włączone i wyłączane w Preferences, a pomijane w trybie Offline i dla kopii zainstalowanej w `/usr` poza `/usr/local`, którą aktualizuje menedżer pakietów. [Oświadczenie o prywatności GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Logowanie do Nexusa | wysyłane | Logowanie otwiera `users.nexusmods.com` w twojej przeglądarce, która przekazuje wynik z powrotem do nasłuchu, jaki Eidos otwiera na `127.0.0.1` tylko na czas tego logowania. Eidos wymienia go następnie na tokeny pod `users.nexusmods.com/oauth/token` i pobiera klucze publiczne, którymi Nexus je podpisuje. [Polityka prywatności Nexus Mods](https://help.nexusmods.com/article/20-privacy-policy) |
| Dane uwierzytelniające Nexusa | przechowywane | Tokeny dostępu i odświeżania, w `~/.config/Colony/Eidos/nexus.ini` z uprawnieniami 0600. Linia `api_key=` zapisana tam przez starszego Eidosa jest zachowywana, ale nigdy nieczytana. Możesz ją usunąć. |
| Żądania do Nexusa | wysyłane | `api.nexusmods.com`, gdy używasz funkcji Nexusa: nazwa twojego konta i status premium, szczegóły modów i plików, sprawdzanie aktualizacji, kolekcje i odnośniki pobierania. Twoje polubienia i śledzone mody są czytane przy każdym sprawdzeniu aktualizacji i zapisywane, gdy naciskasz Endorse lub Track. Wymagania modów, opisy i listy zmian oraz wyszukiwanie kolekcji idą do `api.nexusmods.com/v2/graphql`. Każde żądanie niesie twój token dostępu i podaje Eidosa oraz jego wersję. |
| Pobrania z Nexusa | wysyłane | Pliki, o które prosisz, z hosta CDN Nexusa wskazanego w odnośniku pobierania, zapisywane w folderze pobrań instancji z plikiem `.meta` w formacie MO2 obok każdego z nich. |
| Odnośniki `nxm://` | przechowywane | `eidos nxm --register`, które `install.sh` uruchamia za ciebie, zapisuje `~/.local/share/applications/eidos-nxm.desktop` i ustawia go jako obsługę `nxm://` przez `xdg-mime`, więc przycisk Mod Manager Download na stronie przekazuje swój odnośnik Eidosowi. Pakiet Arch instaluje ten sam wpis dla całego systemu. |
| Masterlisty LOOT | wysyłane | `raw.githubusercontent.com/loot/...`, przy pierwszym sortowaniu LOOT danej gry i za każdym razem, gdy prosisz o aktualizację. Nic twojego nie jest wysyłane. [Oświadczenie o prywatności GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Runtime'y narzędzi | wysyłane | Tylko gdy instalujesz wymagania narzędzia i tylko dla tego, czego pakiet wydania nie dostarczył (pojedynczy plik `eidos-linux` i kompilacja ze źródeł nie dostarczają niczego): runtime .NET 10 z `builds.dotnet.microsoft.com` i instalatory Visual C++ i .NET 8 z `download.visualstudio.microsoft.com`, każde odrzucane, jeśli nie zgadza się z SHA-256 wbudowanym w Eidosa; SDK .NET 10, zawsze z `builds.dotnet.microsoft.com` i sprawdzane tak samo; oraz `winetricks` dla pozostałych wymagań (.NET Framework 4.8, XACT, .NET 6 i 7), który pobiera to, co instaluje, od Microsoftu i z innych hostów, których używa winetricks. [Oświadczenie o ochronie prywatności Microsoft](https://www.microsoft.com/en-us/privacy/privacystatement) |
| Logi sesji | przechowywane | `~/.local/share/Colony/Eidos/logs/`, uprawnienia 0600: dziesięć sesji na instancję, usuwane po 30 dniach. Twój folder domowy jest zapisywany jako `~`, a nazwa użytkownika jako `<user>`, więc log można wkleić do zgłoszenia bez zmian. Nigdy nie opuszczają twojego komputera, chyba że sam je wyślesz. |
| Zapisy uruchomień | przechowywane | `<instance>/logs/sessions/`: dla każdego uruchomienia gry lub narzędzia profil, włączone mody z ich wersjami i identyfikatorami plików Nexusa, kolejność wtyczek, suma kontrolna każdego INI profilu, wersje gry i Eidosa, kod wyjścia i zapisy, które uruchomienie utworzyło. Zachowuje się 50 najnowszych, czyta je `eidos sessions`, a `eidos pack` je pomija. Zostają na twoim komputerze. |
| Raporty aktualizacji | przechowywane | `<instance>/logs/updates/<mod>.json`: co ostatnia aktualizacja lub Replace zmieniła w folderze tego moda. `eidos pack` je pomija. |
| Skróty | przechowywane | `install.sh` zapisuje `eidos.desktop` i jego ikony pod `~/.local/share`; utworzony przez ciebie skrót do narzędzia lub profilu trafia do `~/.local/share/applications`. |
| Powiadomienia pulpitu | ani jedno, ani drugie | Domyślnie wyłączone. Po włączeniu idą do usługi powiadomień twojego pulpitu przez D-Bus (`org.freedesktop.Notifications`) i nazywają zadanie, które się skończyło. |
| Otwierane odnośniki | ani jedno, ani drugie | Strony modów i inne odnośniki otwierają się w twojej własnej przeglądarce przez `xdg-open`. |
| Rozszerzenia | ani jedno, ani drugie | Zainstalowane [rozszerzenia](docs/guide/extensions.md) działają jako osobne programy na twoim komputerze. Ta tabela nie obejmuje tego, co robią. |

## Licencja

Oryginalny kod Eidosa jest objęty licencją GPL-3.0-or-later; zobacz
[LICENSE](../../../LICENSE). Te części są objęte licencją GPL-3.0 bez opcji
„or later”:

- tłumaczenia skryptów OMOD w `eidos-install`; zobacz
  [informacje o pierwotnych autorach](../../../crates/eidos-install/src/install/omod/known_handlers/UPSTREAM.md);
- program pomocniczy `eidos-nif-preview`, zbudowany na dołączonej bibliotece
  nifly; zobacz
  [licencje i informacje o autorach jego składników](../../../crates/eidos-nif-preview/UPSTREAM.md);
- skrzynki `esplugin` i `libloadorder`, z którymi linkuje się kod kolejności
  wczytywania i które deklarują `GPL-3.0`.

Pozostałe skrzynki Rusta w plikach wykonywalnych zachowują własne licencje
(MIT, Apache-2.0, BSD i podobne). Pakiet wydania zawiera ich informacje
licencyjne w `licenses/crates/`, wraz z indeksem każdej skrzynki i jej licencji.

Pliki wykonywalne zawierają też osiem bibliotek DLL z pakietu redystrybucyjnego
DirectX samego Microsoftu (`d3dcompiler_47`, `d3dcompiler_43`, `d3dx9_43` i
`d3dx11_43`, 32- i 64-bitowe), przechowywanych w postaci skompresowanej gzipem
(7,9 MB zamiast 17,9 MB). Eidos rozpakowuje je do prefiksu gry, gdy potrzebuje
ich mod lub narzędzie. Pozostają objęte warunkami redystrybucji
Microsoftu; zobacz ich [pochodzenie](../../../crates/eidos-gamefeatures/assets/PROVENANCE.md).

Pakiet wydania zawiera też w `runtimes/` instalatory Visual C++ 2015-2022,
instalator .NET 8 Desktop Runtime i zip runtime'u .NET 10, w postaci, w jakiej
publikuje je Microsoft. Ich warunki są w `licenses/microsoft-runtimes/`
(`vc_redist.txt`, `dotnet.txt`).

### Podziękowania

- [ModOrganizer2](https://github.com/ModOrganizer2/modorganizer) i
  [usvfs](https://github.com/ModOrganizer2/usvfs): Eidos odtwarza ich zachowanie,
  a jego zgodność z MO2 sprawdzono względem ich kodu źródłowego
- [LOOT](https://loot.github.io/): silnik sortowania, przez libloot
- [Fluorine-Manager](https://github.com/SulfurNitride/Fluorine-Manager),
  [Limo](https://github.com/limo-app/limo) i inne linuksowe menedżery:
  [project/landscape.md](../../../docs/project/landscape.md) (po angielsku)
  porównuje Eidos z każdym z nich
