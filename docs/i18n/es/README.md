<!-- eidos-i18n: source=README.md sha=38e5a9b2ca920843d915c64d86cd6b89d8719221 -->

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/brand/png/eidos-logo-1024.png">
  <img src="../../../assets/brand/png/eidos-logo-light-1024.png" alt="Logo de Eidos: una E de barras rotas junto a un rombo hueco" width="280">
</picture>

# Eidos

Un gestor de mods nativo de Linux que funciona como Mod
Organizer 2 y nunca escribe en la carpeta de tu juego.

[![Latest release](https://img.shields.io/github/v/release/Project-Colony/Eidos?label=release&color=801f2c)](https://github.com/Project-Colony/Eidos/releases/latest)
[![CI](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-801f2c)](../../../LICENSE)
[![Platform: Linux](https://img.shields.io/badge/platform-linux-801f2c)](#instalación)
[![Colony app: system](https://img.shields.io/badge/Colony-system-801f2c)](https://github.com/Project-Colony/Colony)

[Instalación](#instalación) | [Opciones de lanzamiento de Steam](#opciones-de-lanzamiento-de-steam) | [Juegos compatibles](#juegos-compatibles) | [Documentación](docs/README.md) | [Traducciones](#traducciones) | [Privacidad](#privacidad) | [Versiones](https://github.com/Project-Colony/Eidos/releases)

</div>

En Linux, Mod Organizer 2 se ejecuta con Wine. Limo escribe enlaces en la
carpeta del juego, y Fluorine-Manager monta una vista de tus mods que cualquier
programa del sistema puede ver. Eidos es un programa nativo que construye una
vista combinada de tus mods en cada lanzamiento: un montaje FUSE dentro de un
espacio de nombres de montaje que solo ven los procesos del juego. No se copia
nada en la carpeta del juego, así que un cierre inesperado no deja nada que
limpiar. Eidos tiene definiciones de juego para Skyrim, Fallout, Oblivion,
Morrowind, Starfield y Enderal, y también para Stellar Blade, Stardew Valley,
7 Days to Die y Crimson Desert.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/screenshots/main-window.png">
  <img src="../../../assets/screenshots/main-window-light.png" alt="La ventana principal de Eidos con una instancia de Skyrim Special Edition. A la izquierda: la lista de mods en orden de prioridad, agrupada bajo separadores de colores llamados Essentials, User Interface y Gameplay, con la fila Overwrite al final. A la derecha: la pestaña Plugins con el orden de carga, el índice de mod de cada plugin y un botón Sort with LOOT." width="100%">
</picture>

> [!NOTE]
> El autor juega a diario a Skyrim SE a través de Eidos, con SKSE,
> precargadores del script extender, Creation Club, órdenes de carga ordenados
> con LOOT y partidas por perfil. Hasta ahora es la única familia de juegos
> probada en juego real. Otros diez juegos de Bethesda y cuatro más están
> cableados y necesitan probadores (consulta
> [Juegos compatibles](#juegos-compatibles)). Los resultados de esos juegos van
> al [gestor de incidencias](https://github.com/Project-Colony/Eidos/issues).

## Por qué Eidos

- La vista combinada vive en un espacio de nombres de montaje privado que solo
  puede ver el árbol de procesos del juego. Los demás programas, incluido un
  segundo juego, ven la carpeta real del juego. Cuando el juego termina o se
  mata, o el equipo pierde la corriente, el espacio de nombres desaparece con
  sus procesos.
- Cada perfil tiene sus propios `modlist.txt`, `plugins.txt`, `loadorder.txt`,
  INI y partidas, sobre una única carpeta `mods/` que comparten todos los
  perfiles. Al lanzar, los archivos de plugins y la carpeta de partidas del
  perfil se montan con bind sobre las rutas propias del juego, así que cambiar
  de perfil cambia a la vez el orden de carga y las partidas.
- Eidos no instala ningún ayudante setuid ni demonio del sistema, y no necesita
  ni `sudo setcap` ni editar `/etc/fuse.conf`. El demonio FUSE se ejecuta como
  tu usuario durante un lanzamiento y termina con el juego.
- Antes de cada ejecución, Eidos guarda una instantánea del orden de carga. Si
  un cierre inesperado daña `plugins.txt`, la pestaña Diagnostics lo compara con
  la instantánea, y *Restore the pre-session order* devuelve el orden anterior.
  Si el juego deja un `plugins.txt` con todos los plugins desactivados, Eidos
  conserva el orden de carga del perfil y muestra el motivo.
- *Test run* inicia el juego con los mods del perfil, sin mods, o solo con los
  mods activados que selecciones y sus masters. Las partidas, los cambios de
  INI, el estado de los plugins, la salida del Overwrite y los registros de esa
  ejecución van a `<instance>/test-run/`, y al terminar el juego conservas o
  descartas cada grupo. Las escrituras fuera de ellos, como las del registro de
  Wine, no se redirigen
  ([Ejecuciones de prueba](docs/guide/usage.md#ejecuciones-de-prueba)).
- Eidos indexa las capas de solo lectura una vez al montar, así que encontrar
  un archivo es una única búsqueda hash en lugar de una comprobación en cada
  carpeta de mod. En una instancia real de Skyrim SE jugada con normalidad, eso
  bajó la carga de una partida de unos 20 segundos a 6 o 7, y los escaneos de
  directorio de una sesión de 5,6 millones a 335 mil
  ([internals/performance.md](../../../docs/internals/performance.md)).

### Cómo se compara

| | Eidos | MO2 con Wine | Fluorine-Manager | Limo / desplegadores por enlaces |
|---|---|---|---|---|
| El gestor se ejecuta de forma nativa | sí | no, una aplicación de Windows en Wine | sí (port a Qt) | sí |
| Carpeta del juego intacta | sí, siempre | sí | sí | no, se escriben enlaces en ella |
| Vista combinada visible para | solo el juego | solo el juego | todo el sistema | no aplica |
| Limpieza tras un cierre inesperado | ninguna | ninguna | recuperación de montajes obsoletos | desdespliegue manual |
| Mods root (ENB, precargadores) | sí, de forma nativa | requiere un plugin | requiere un plugin | parcial |
| Privilegios necesarios | ninguno | ninguno | edición de `/etc/fuse.conf` | ninguno |

[project/landscape.md](../../../docs/project/landscape.md) tiene una tabla más
larga con cada enfoque en Linux.

## Funciona como Mod Organizer 2

La ventana principal tiene la disposición de dos paneles de MO2. La lista de
mods de la izquierda está en orden de prioridad: un mod más abajo en la lista
gana sus conflictos de archivos frente a los mods que tiene encima. La fila
Overwrite, al final, gana frente a todos. Contiene los archivos que el juego y
tus herramientas escriben a través de la vista combinada. El panel derecho tiene
la pestaña Plugins con el orden de carga, y las pestañas Data, Conflicts,
Overwrite, Archives, Saves, Downloads y Diagnostics. Los perfiles, los
separadores, las categorías y el asistente del primer arranque funcionan como en
MO2.

Eidos lee y escribe los propios archivos de MO2, así que una instalación de MO2
se trae tal cual:

- Una lista de Wabbajack instalada con CLF3 o Jackify, u otra instancia de MO2,
  se abre como una instancia portátil de Eidos. Eidos lee su carpeta `mods/`,
  cada `profiles/<name>/modlist.txt` y las listas de plugins, y conserva su
  `ModOrganizer.ini`.
- Eidos edita el `meta.ini` de un mod en su sitio y conserva byte a byte cada
  clave que no cambia, así que la versión, el id de Nexus, la categoría y el
  respaldo que venían de MO2 vuelven sin cambios.
- Un archivo oculto recibe el sufijo `.mohidden` de MO2, el catálogo de
  categorías es el `categories.dat` y el `nexuscatmap.dat` de MO2, y cada
  descarga de Nexus recibe a su lado un archivo `.meta` en formato MO2.
- *Import from MO2*, en el menú del perfil, toma el orden de mods y el orden de
  carga de un perfil de MO2 (`eidos import <game> <mo2-profile>` en una
  terminal). *Import from ModOrganizer.ini*, en el diálogo Executables, añade
  las herramientas de una lista de Wabbajack o de una instancia de MO2
  (`eidos tool <game> import-mo2 --write`). `eidos export` escribe el formato
  CSV de MO2.

## Un lanzamiento, paso a paso

```mermaid
flowchart TB
    accTitle: Cómo funciona un lanzamiento a través de Eidos
    accDescr: La tienda inicia eidos-gui, que ejecuta eidos play. eidos play crea un espacio de nombres de montaje privado que contiene una unión FUSE del Overwrite, los mods y la carpeta Data propia del juego en la ruta Data del juego. El juego lee la vista combinada y sus escrituras aterrizan en el Overwrite. Los demás programas solo ven la carpeta real del juego, en la que nunca se escribe.

    STORE["Steam, Heroic o Legendary<br/>eidos-gui %command% o wrapper"]
    GUI["eidos-gui<br/>la ventana, no monta nada"]
    CLI["eidos play<br/>monta, ejecuta el juego, desmonta"]

    subgraph NS["Espacio de nombres de montaje privado, uno por lanzamiento"]
        subgraph STACK["Unión de Data, primero la capa más alta"]
            OW["Overwrite<br/>la capa escribible"]
            MODS["Mods activados<br/>por prioridad, gana el de arriba"]
            BASE["Data del juego<br/>capa más baja"]
        end
        VIEW["Vista combinada<br/>FUSE, en la ruta Data propia del juego"]
        GAME["Proton y el juego"]
    end

    DISK[("Carpeta del juego en disco<br/>nunca se escribe")]
    OTHER["Otros programas<br/>gestor de archivos, copias de seguridad, un segundo juego"]

    STORE --> GUI
    GUI -->|Run| CLI
    CLI -->|crea| NS
    OW ~~~ MODS ~~~ BASE
    STACK --> VIEW
    VIEW -->|servida a| GAME
    GAME -.->|archivos nuevos y modificados| OW
    DISK -.->|montaje bind| BASE
    OTHER -->|solo ven| DISK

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

Las cajas granate son partes de Eidos. El Overwrite, con el borde cobrizo, es la
única capa escribible.

1. La tienda inicia `eidos-gui` con la orden del juego: Steam mediante la opción
   de lanzamiento del juego, Heroic o Legendary mediante Eidos fijado como
   wrapper del juego. Todavía no hay nada montado.
2. *Run* inicia `eidos play`, que crea un espacio de nombres de montaje privado.
3. Dentro, `eidos play` monta con bind la carpeta Data real del juego en la
   instancia como capa más baja y monta la vista combinada en la ruta Data
   propia del juego: los mods activados sobre la carpeta Data en orden de
   prioridad, y el Overwrite encima como única capa escribible.
4. Las partidas y los archivos de plugins del perfil se montan con bind sobre
   las rutas del juego. Una segunda unión cubre la raíz del juego cuando los
   mods root la necesitan.
5. Proton y el juego arrancan dentro del espacio de nombres, con la orden que
   pasó la tienda. Eidos nunca arranca el juego él mismo con Proton. Cuando el
   juego termina, el espacio de nombres y sus montajes desaparecen con él.

[internals/architecture.md](../../../docs/internals/architecture.md) explica el
diseño y por qué usa FUSE.

## Qué hace

<table>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/conflicts-pane.png" width="100%" alt="Pestaña Conflicts: los siete mods en conflicto con cuántos de sus archivos en disputa gana cada uno, luego los ocho archivos de textura en disputa del mod seleccionado, Skyrim 202X, cada uno marcado como ganado o perdido frente a Cathedral Landscapes o Majestic Mountains, y un conflicto de un miembro de archivo con su ganador"><br><sub>Conflicts: cada archivo en disputa y el mod que lo gana</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/executables-dialog.png" width="100%" alt="El diálogo Executables con DynDOLOD seleccionado: su ruta, sus prerrequisitos con tres DLL incluidas con Eidos y .NET 10 no encontrado, Capture output into dejado en el Overwrite, y los botones Pin to top, Hide from picker y Desktop shortcut"><br><sub>Executables: los prerrequisitos de una herramienta y adónde va su salida</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/data-pane.png" width="100%" alt="Pestaña Data: la carpeta Data combinada como árbol, con el mod o el Overwrite que aporta cada carpeta y archivo, y botones Reveal, View y Hide en cada fila"><br><sub>Data: la vista combinada como árbol, y el mod del que viene cada archivo</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/diagnostics-pane.png" width="100%" alt="Pestaña Diagnostics sin problemas encontrados: tarjetas para los archivos del juego con un botón Freeze this version, el tamaño de la ventana, el passthrough de FUSE, nueve plugins cuyos límites de registros no se pudieron comprobar, los masters, archivos generados que quedaron en el Overwrite, la versión de Proton con un botón Rebuild prefix, un archivo que ningún plugin carga, y los ocho plugins del script extender que se cargaron"><br><sub>Diagnostics: lo que se comprueba antes y después de una ejecución</sub></td>
  </tr>
  <tr>
    <td colspan="2" valign="top"><img src="../../../assets/screenshots/fomod-installer-top.jpg" width="100%" alt="Un instalador FOMOD en el paso 1 de 2: una elección de texturas 1K, 2K o 4K, dos extras opcionales, una imagen de vista previa de la opción seleccionada y su descripción"><br><sub>Un instalador FOMOD, con la imagen y la descripción de la opción</sub></td>
  </tr>
</table>

### Mods y plugins

- Eidos instala archivos simples, asistentes FOMOD, paquetes BAIN de Wrye Bash,
  contenedores OMOD con scripts de OBMM compatibles, y cualquier otra cosa
  mediante un selector manual. Reinstalar o actualizar un mod FOMOD abre el
  asistente con las respuestas de su última instalación.
- Los mods root (precargadores del script extender, ENB, Engine Fixes)
  funcionan sin plugin Root Builder.
- El orden de carga trae la ordenación de LOOT integrada, los índices de mod
  tal como los calcula el juego, avisos de masters ausentes, y tu contenido de
  DLC y Creation Club como filas no gestionadas. Los plugins que LOOT marca como
  sucios los limpia el QuickAutoClean de xEdit en un mod `Cleaned plugins`,
  nunca en su sitio.
- Ctrl+Z y Ctrl+Mayús+Z deshacen y rehacen los cambios en la lista de mods y en
  el orden de carga. Con partidas de Skyrim y Fallout 4, desactivar o quitar un
  mod que usa una de las tres partidas más recientes del perfil pide
  confirmación antes y nombra los plugins.

Las columnas, los filtros y los gestos de ratón de la lista de mods están en
[usage.md](docs/guide/usage.md#la-lista-de-mods), y cada pestaña de la ventana
en [Las pestañas](docs/guide/usage.md#las-pestañas).

### Instancias y perfiles

- Una instancia es global, guardada bajo
  `~/.local/share/Colony/Eidos/instances/`, o portátil: una carpeta autónoma
  que puedes poner donde quieras y mover, como las instancias portátiles de
  MO2. La ventana, el lanzamiento desde Steam y cada orden de la CLI usan la
  que usaste por última vez, y cada orden acepta la carpeta de una instancia en
  lugar de un identificador de juego
  ([usage.md](docs/guide/usage.md#instancias-globales-y-portátiles)).
- Las partidas pertenecen al perfil. Con partidas de Skyrim y Fallout 4, Eidos
  compara cada partida con tus plugins actuales y ofrece un botón que activa lo
  que necesita. Tras cada sesión, las partidas más recientes se copian de
  vuelta al prefijo para Steam Cloud.
- Una instancia puede ejecutar el juego desde una copia de su carpeta: la copia
  propia de una lista de Wabbajack, o la que crea *Freeze this version*, de
  modo que una actualización de la tienda no cambia los archivos con los que se
  ejecuta el juego
  ([usage.md](docs/guide/usage.md#archivos-del-juego-la-instalación-de-la-tienda-o-una-copia)).
- Un perfil puede llevar variables de lanzamiento y wrappers para las
  ejecuciones de su juego y de sus herramientas, y *Backups* conserva puntos de
  restauración de su lista de mods, su orden de carga y sus INI.
  `eidos sessions` lista las ejecuciones registradas y compara una con el
  estado actual.
- Eidos 1.18.4 y anteriores guardaban sus archivos en `~/.config/eidos/`,
  `~/.local/share/eidos/` y `~/.local/state/`. El primer lanzamiento de una
  versión más nueva los traslada a las carpetas de Colony que aparecen en
  [Privacidad](#privacidad)
  ([internals/paths.md](../../../docs/internals/paths.md#moving-off-the-old-layout)).

### Nexus

- Iniciar sesión en Nexus, en tu navegador, permite a Eidos recibir los enlaces
  Mod Manager Download del sitio, buscar actualizaciones y mostrar a los
  autores. `eidos nxm --register`, que `install.sh` ejecuta por ti, convierte a
  Eidos en el manejador de `nxm://`.
- Una actualización sigue la cadena de sucesores que el autor fijó en Nexus y
  reemplaza la carpeta del mod con el archivo nuevo, con una copia de seguridad
  de la antigua ofrecida. El mod conserva su prioridad y su estado de
  activación, y se repiten las respuestas de FOMOD guardadas en la instalación.
- Las colecciones se instalan a partir de sus recetas, con progreso reanudable
  y un informe de los pasos que Eidos no admite. Con una cuenta gratuita, Eidos
  abre por turnos la página de Nexus de cada archivo requerido que falta, y tú
  pulsas el botón de descarga de la página
  ([usage.md](docs/guide/usage.md#instalar-una-colección-de-nexus)).
- *Offline mode* (Preferences, Nexus) detiene el acceso a Nexus y la
  comprobación diaria de versiones.

### Herramientas

- xEdit, BodySlide, DynDOLOD y otras herramientas de modding se ejecutan a
  través de la vista combinada dentro del prefijo de Wine del juego (el prefijo
  de Proton de Steam, o el que configuró Heroic). Lo que escriben aterriza en el
  Overwrite, y *Create mod...* lo mueve a un mod nuevo.
- Para Skyrim SE, Eidos encuentra SSEEdit, SSEEdit QuickAutoClean, PGPatcher,
  Pandora, Nemesis, FNIS, BodySlide, DynDOLOD, TexGen, xLODGen, Synthesis y
  BethINI Pie en la carpeta del juego, dentro de un mod, o en la carpeta de
  herramientas que guardas junto a tus juegos, cada una con los runtimes que
  necesita. Los demás juegos tienen su propia lista.
- No se descarga nada hasta que instalas los prerrequisitos de una herramienta.
  El paquete de versión trae los instaladores de Visual C++ 2015-2022 y .NET 8
  Desktop Runtime de Microsoft y el runtime de .NET 10. Sin el paquete, Eidos
  descarga los mismos archivos de Microsoft y comprueba cada uno con el SHA-256
  integrado en Eidos.

[guide/tools.md](docs/guide/tools.md) cubre la configuración, los runtimes y la
salida de cada herramienta.

### Diagnostics

La pestaña Diagnostics lista masters ausentes, archivos que ningún plugin carga,
desajustes de la lista de mods y un orden de carga dañado, y, tras una
ejecución, los plugins que el registro del script extender da como cargados.
Otras tarjetas comprueban el script extender frente a la versión del juego, la
opción de lanzamiento de Steam, la versión de Proton, `PROTON_ENABLE_NVAPI` para
DLSS, `enblocal.ini`, `vm.max_map_count` y el registro de cierre de la última
sesión; [troubleshooting.md](docs/guide/troubleshooting.md#tarjetas-health)
lista cada tarjeta.

*Find the mod behind a problem* repite ejecuciones de prueba con la mitad de los
sospechosos cada vez, así que 200 sospechosos llevan unas 8 ejecuciones
([usage.md](docs/guide/usage.md#encontrar-el-mod-detrás-de-un-problema)).
`eidos check <instance> [--json]` ejecuta las comprobaciones que no necesitan
ventana y termina con 1 cuando encuentra un problema. *Copy report* copia un
informe con tu carpeta personal escrita como `~` y tu nombre de usuario como
`<user>`, y *Save tree* en la pestaña Data escribe el árbol Data combinado con
el origen de cada archivo, censurado del mismo modo.

## Juegos compatibles

| Juego | Estado | Notas |
|---|---|---|
| Skyrim Special Edition y Anniversary Edition | se juega a diario | SKSE, precargadores, Creation Club, LOOT |
| Fallout 4 | cableado de punta a punta, necesita probadores | F4SE sustituido automáticamente, invalidación de archivos, orden de carga con asteriscos, LOOT, partidas `.fos` ([guide/fallout4.md](docs/guide/fallout4.md)) |
| Skyrim LE, Skyrim VR, Enderal SE, Fallout 4 VR, Starfield | cableado, necesita probadores | |
| Fallout 3, Fallout NV, Oblivion, Morrowind | cableado, necesita probadores | el juego ordena los plugins por fecha de archivo; Eidos fija las fechas solo dentro del montaje, un orden por perfil |
| Stellar Blade | cableado, necesita probadores | mods `.pak` de Unreal en `~mods` |
| Stardew Valley | cableado, necesita probadores | mods de SMAPI, con SMAPI instalado por separado; solo la versión de Windows con Proton |
| 7 Days to Die | cableado, necesita probadores | carpetas `Mods/` junto al juego |
| Crimson Desert | cableado, necesita probadores | solo mods de código (ASI, ReShade, DLL de cargadores en `bin64`); los mods de datos PAZ no se admiten |

Un juego es un archivo TOML, y el tuyo puede ir en
`~/.config/Colony/Eidos/games/` sin recompilar
([internals/adding-games.md](../../../docs/internals/adding-games.md)).

## Instalación

Necesitas:

- Linux x86_64. Los binarios publicados necesitan glibc 2.39 o posterior.
- FUSE 3: `fusermount3` en tu `PATH` y un `/dev/fuse` que tu usuario pueda
  abrir.
- Un binario de 7-Zip (`7z`, `7zz` o `7za`) para los archivos de mods.
- Un juego de Proton que su tienda haya iniciado una vez, para que exista su
  prefijo de Wine. Eidos detecta la copia de Steam de cada juego de
  [Juegos compatibles](#juegos-compatibles). También detecta las copias de GOG
  y Epic de Skyrim SE, las copias de Epic de Fallout 3 y Fallout: New Vegas, y
  la copia de GOG de Stardew Valley, que se ejecutan con Heroic o Legendary.
- Espacios de nombres de usuario sin privilegios. Cuando un ajuste del kernel
  los bloquea (`kernel.unprivileged_userns_clone=0`,
  `user.max_user_namespaces=0`, o `kernel.apparmor_restrict_unprivileged_userns=1`
  de AppArmor), el error de lanzamiento lo nombra y da la orden `sudo sysctl`
  que lo cambia.

Después:

1. Instala Eidos desde Colony, o descarga `eidos-linux-bundle.tar.gz` de la
   [última versión](https://github.com/Project-Colony/Eidos/releases/latest),
   descomprímelo y ejecuta `./install.sh` (consulta
   [Descarga directa del binario](#descarga-directa-del-binario)).
2. En Steam, haz clic derecho en el juego, abre Propiedades y pon en sus
   opciones de lanzamiento la ruta absoluta de Eidos seguida de `%command%`,
   como en la tabla de abajo.
3. Pulsa Jugar. Eidos se abre en la instancia de ese juego. Instala mods,
   ordena con LOOT y luego pulsa *Run* para iniciar el juego a través de la
   vista combinada.

| Instalación | Opción de lanzamiento o wrapper | Guía |
|---|---|---|
| Colony | `~/.local/share/Colony/apps/Eidos/eidos-linux %command%` | [Mediante Colony](docs/guide/install.md#mediante-colony) |
| Paquete de versión | `~/.local/bin/eidos-gui %command%`, o `/usr/local/bin/eidos-gui %command%` tras `./install.sh --system` | [Un paquete de versión](docs/guide/install.md#un-paquete-de-versión) |
| Paquete de Arch | `/usr/bin/eidos-gui %command%` | [Arch](docs/guide/install.md#arch) |
| Compilación desde el código fuente con `just install` | `~/.local/bin/eidos-gui %command%` | [Desde el código fuente](docs/guide/install.md#desde-el-código-fuente) |
| Heroic, para las copias de GOG y Epic de arriba | En los ajustes del juego en Heroic, un wrapper con la ruta absoluta de `eidos-gui` (o `eidos-linux`) como ejecutable y sin argumentos | [Lanzar el juego](docs/guide/usage.md#lanzar-el-juego) |
| Legendary por sí solo | `wrapper =` y la ruta absoluta de `eidos-gui` (o `eidos-linux`) en la sección `[<app>]` del juego de `~/.config/legendary/config.ini`, o en `[default]` | [Lanzar el juego](docs/guide/usage.md#lanzar-el-juego) |

### Mediante Colony (recomendado)

Busca Eidos en [Colony](https://github.com/Project-Colony/Colony) e instálalo.
Las actualizaciones llegan a través del lanzador. Colony instala un solo
archivo, `eidos-linux`: la ventana, y también la línea de órdenes `eidos` cuando
se llama a través de un enlace llamado `eidos`. Ese archivo no trae ni el
programa auxiliar de vista previa de modelos NIF ni los runtimes de Microsoft
del paquete de versión. Sin el programa auxiliar, el panel de vista previa
muestra un aviso y todo lo demás funciona, y Eidos descarga un runtime de
Microsoft cuando instalas los prerrequisitos de una herramienta.
[install.md](docs/guide/install.md#mediante-colony) explica el enlace `eidos` y
el manejador de descargas de Nexus.

### Arch Linux

Eidos no está en el AUR. Desde un clon de este repositorio, el PKGBUILD compila
el `main` actual como el paquete `eidos-git`:

```bash
cd packaging && makepkg -si
```

Instala `eidos`, `eidos-gui`, `eidos-nif-preview`, `eidos-fuse` y
`eidos-launch` en `/usr/bin`, con un manejador de `nxm://` para todo el sistema,
una entrada de escritorio y los iconos, y depende de `fuse3`, `7zip` y
`xdg-utils`. No trae carpeta `runtimes/`, así que los runtimes de Microsoft se
descargan cuando una herramienta los necesita. Para actualizar, vuelve a
ejecutar `makepkg -si`.

### Descarga directa del binario

Descarga un archivo de la
[última versión](https://github.com/Project-Colony/Eidos/releases/latest):

| Archivo | Qué es |
|---|---|
| `eidos-linux` | el programa completo en un solo archivo, tal como lo instala Colony |
| `eidos-linux-bundle.tar.gz` | `eidos`, `eidos-gui`, el programa auxiliar de vista previa NIF, los instaladores de Visual C++ 2015-2022 y .NET 8 Desktop Runtime y el runtime de .NET 10, iconos, avisos de licencia y un instalador que registra la entrada de escritorio y el manejador de descargas de Nexus |

Comprueba primero la descarga, como muestra la
[Política de firma de código](#política-de-firma-de-código), y luego:

```bash
tar xzf eidos-linux-bundle.tar.gz
cd eidos-linux-bundle
./install.sh
```

El instalador pone los binarios en `~/.local/bin` sin sudo y copia los
`runtimes/` del paquete a `~/.local/share/Colony/Eidos/runtimes`. Sus opciones
(`--system`, `--bindir DIR`, `--from DIR`, y `--cap` para el passthrough
experimental de FUSE) están en
[install.md](docs/guide/install.md#un-paquete-de-versión).

Eidos no se actualiza solo. Para actualizar, ejecuta el `install.sh` del paquete
nuevo ([Actualizar](docs/guide/install.md#actualizar) explica las otras vías).
Cuando sale una versión más nueva, aparece un enlace a sus notas de versión
después de Help en la barra de menús; la fila Comprobación de versiones de
[Privacidad](#privacidad) dice cuándo comprueba Eidos.

### Compilar desde el código fuente

```bash
git clone https://github.com/Project-Colony/Eidos && cd Eidos
just build
just install
```

Requiere Rust 1.100 o posterior, además de `just`, CMake 3.20+ y un compilador
C++17 para el programa auxiliar de vista previa NIF. `just build` usa el perfil
release, con una unidad de generación de código y LTO completo, y
`just profile=dev build` compila más rápido.
[install.md](docs/guide/install.md#desde-el-código-fuente) da los tiempos de
compilación, los tamaños de los binarios y las órdenes sin `just`.

### Opciones de lanzamiento de Steam

Eidos se ejecuta como la orden de lanzamiento del juego, que es como llega a
montar antes de que el juego arranque. La mayoría de las instalaciones solo
necesitan esta línea:

```
~/.local/bin/eidos-gui %command%
```

> [!IMPORTANT]
> Steam no lee tu `PATH`. Escribe la ruta absoluta de tu instalación, tal como
> la da la tabla de [Instalación](#instalación). Desde Colony es
> `~/.local/share/Colony/apps/Eidos/eidos-linux`.

Si abres Eidos tú mismo en lugar de pulsar Jugar, *Run* entrega el juego a su
tienda: ejecuta `steam -applaunch <appid>`, abre un enlace `heroic://launch` o
ejecuta `legendary launch <app>`. La tienda aplica entonces la opción de
lanzamiento o el wrapper y vuelve a iniciar Eidos, y pulsas *Run* en esa
ventana. Cuando falta el ajuste de la tienda, *Run* no inicia nada y muestra qué
ajuste añadir. Con *Start the game at once when a store opens Eidos*
(Preferences, desactivado por defecto), Eidos ejecuta las comprobaciones de
Diagnostics y arranca el juego sin mostrar su ventana cuando nada necesita
atención.

Las variables de entorno van delante de esa línea. Puedes combinarlas.

| Para conseguir | Pon delante de la línea |
|---|---|
| DLSS con Community Shaders | `PROTON_ENABLE_NVAPI=1`. Sin ella DLSS no arranca y no aparece ningún error; la lista completa está en [guide/graphics.md](docs/guide/graphics.md) |
| un contador de FPS en pantalla | `DXVK_HUD=fps` |
| interpolación de fotogramas a nivel de controlador, sin ningún mod (RTX 40/50) | `NVPRESENT_ENABLE_SMOOTH_MOTION=1`, nunca junto con la generación de fotogramas de Community Shaders |
| registros detallados para un informe de errores | `EIDOS_LOG=debug` (los registros de sesión aterrizan en `~/.local/share/Colony/Eidos/logs/`) |
| este lanzamiento fijado a una instancia portátil | `EIDOS_INSTANCE=/path/to/folder`. Sin ella Eidos abre la instancia que usaste por última vez |
| la ventana en un lanzamiento con *Start the game at once* activado | `EIDOS_WINDOW=1` |

Para Community Shaders con DLSS y generación de fotogramas, la línea queda así:

```
PROTON_ENABLE_NVAPI=1 ~/.local/bin/eidos-gui %command%
```

Las mismas variables pueden ir en cambio en las variables de lanzamiento de un
perfil, lo que las mantiene por perfil y las aplica también a las ejecuciones
de herramientas
([usage.md](docs/guide/usage.md#variables-y-wrappers-por-perfil)). Los
interruptores de depuración del montaje (`EIDOS_FUSE_STATS`,
`EIDOS_FUSE_THREADS`, `EIDOS_FUSE_TRACE`, y los conmutadores de bisección de
caché e índice) están en
[troubleshooting.md](docs/guide/troubleshooting.md#diagnosticar-el-vfs), y
[Por qué el passthrough está desactivado por defecto](docs/guide/troubleshooting.md#por-qué-el-passthrough-está-desactivado-por-defecto)
trata `EIDOS_FUSE_PASSTHROUGH`.

## Documentación

Todo está en [docs/](../../../docs/), indexado según quién lee en
[docs/README.md](docs/README.md). Las páginas que necesita la mayoría:

| Documento | Qué cubre |
|---|---|
| [guide/install.md](docs/guide/install.md) | poner Eidos en tu máquina y apuntar Steam hacia él |
| [guide/usage.md](docs/guide/usage.md) | la CLI y la interfaz gráfica, de principio a fin |
| [guide/tools.md](docs/guide/tools.md) | xEdit, BodySlide, DynDOLOD: cómo añadirlos, y los runtimes que su nombre selecciona |
| [guide/fallout4.md](docs/guide/fallout4.md) | Fallout 4: por qué no necesita ningún truco de lanzamiento, las ramas de versión, el cierre por restos de armas en NVIDIA |
| [guide/graphics.md](docs/guide/graphics.md) | Community Shaders, DLSS y generación de fotogramas: la opción de lanzamiento, y los ajustes que los detienen sin ningún error |
| [guide/troubleshooting.md](docs/guide/troubleshooting.md) | cuando algo parece ir mal: interruptores, contadores, problemas conocidos |

[SECURITY.md](../../../SECURITY.md) tiene la política de seguridad y cómo
informar de una vulnerabilidad.

## Traducciones

Las páginas que un jugador necesita están traducidas a 15 idiomas. El inglés es
la referencia: cuando una traducción no concuerda con él, el archivo en inglés
es el que tiene razón.

[Français](../fr/README.md) | [Русский](../ru/README.md) | [Deutsch](../de/README.md) | [Español](README.md) | [Português (BR)](../pt-BR/README.md) | [简体中文](../zh-CN/README.md) | [Polski](../pl/README.md) | [Italiano](../it/README.md) | [Українська](../uk/README.md) | [日本語](../ja/README.md) | [繁體中文](../zh-TW/README.md) | [Čeština](../cs/README.md) | [한국어](../ko/README.md) | [Türkçe](../tr/README.md) | [Nederlands](../nl/README.md)

Todo lo demás está en inglés: `docs/internals/`, `docs/project/`,
`CHANGELOG.md` y `SECURITY.md`. Cada traducción lleva el hash del archivo en
inglés del que se hizo, y CI falla hasta que una traducción desactualizada se
actualiza y se vuelve a sellar
([internals/contributing.md](../../../docs/internals/contributing.md#build-and-test)).

## Política de firma de código

Cada archivo de una versión lo firma la organización Project Colony en CI, nunca en
la máquina de un desarrollador. Junto a cada archivo, en la página de la versión:

| Archivo | Qué es |
|---|---|
| `<asset>.sig` | una firma ed25519 del archivo, hecha con la clave de publicación de la organización |
| `<asset>.meta` | tres líneas que vinculan el archivo a su nombre, su sha256 y la versión publicada |
| `<asset>.meta.sig` | una firma ed25519 del `.meta` |

La clave privada es un secreto de la organización, que solo usa el
[flujo de trabajo sign-and-publish](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/.github/workflows/sign-and-publish.yml)
compartido, en un trabajo que no compila nada; los trabajos que compilan Eidos nunca
la ven. Colony comprueba los tres archivos antes de instalar o actualizar Eidos, y
rechaza una versión más antigua que la instalada. Para comprobar tú mismo una descarga
con OpenSSL 3 (las mismas órdenes sirven para cualquier archivo):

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

Cómo se compilan, firman y publican las versiones:
[design/releases.md](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/design/releases.md#5-signing).

## Privacidad

Eidos no envía telemetría, ni analíticas, ni informes de fallos. Solo se conecta a los
servidores de esta tabla, y solo para la acción que allí se indica. Offline mode
(Preferences, Nexus) detiene toda conexión con Nexus y la comprobación diaria de
versiones.

| Datos | Guardados o enviados | Dónde, y por qué |
|---|---|---|
| Preferencias, lista de instancias, definiciones de juegos y manifiestos de extensiones | guardados | `~/.config/Colony/Eidos/` |
| Instancias, runtimes de herramientas, registros de sesión | guardados | `~/.local/share/Colony/Eidos/`, o la carpeta que elegiste para una instancia portátil |
| Masterlists de LOOT | guardadas | `~/.cache/Colony/Eidos/loot/` |
| Comprobación de versiones | enviada | Al arrancar, como mucho una vez al día, una petición a `api.github.com/repos/Project-Colony/Eidos/releases/latest`. Eidos lee solo la etiqueta de la versión y no descarga nada. Está activada por defecto y se desactiva en Preferences, y se omite en Offline mode y para una copia instalada bajo `/usr` fuera de `/usr/local`, que actualiza un gestor de paquetes. [Declaración de privacidad de GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Inicio de sesión en Nexus | enviado | Iniciar sesión abre `users.nexusmods.com` en tu navegador, que devuelve el resultado a un receptor que Eidos abre en `127.0.0.1` solo para ese inicio de sesión. Eidos lo canjea después por tokens en `users.nexusmods.com/oauth/token` y obtiene las claves públicas con las que Nexus los firma. [Política de privacidad de Nexus Mods](https://help.nexusmods.com/article/20-privacy-policy) |
| Credenciales de Nexus | guardadas | Los tokens de acceso y de renovación, en `~/.config/Colony/Eidos/nexus.ini` con modo 0600. Una línea `api_key=` escrita allí por un Eidos más antiguo se conserva pero nunca se lee. Puedes borrarla. |
| Peticiones a Nexus | enviadas | `api.nexusmods.com`, cuando usas una función de Nexus: tu nombre de cuenta y tu estado premium, los detalles de mods y archivos, las comprobaciones de actualizaciones, las colecciones y los enlaces de descarga. Tus respaldos y tus mods seguidos se leen en cada comprobación de actualizaciones y se escriben cuando pulsas Endorse o Track. Los requisitos de los mods, las descripciones y los registros de cambios, y la búsqueda de colecciones, van a `api.nexusmods.com/v2/graphql`. Cada petición lleva tu token de acceso y nombra a Eidos y su versión. |
| Descargas de Nexus | enviadas | Los archivos que pides, desde el servidor CDN de Nexus que indica el enlace de descarga, guardados en la carpeta de descargas de la instancia con un `.meta` en formato MO2 junto a cada uno. |
| Enlaces `nxm://` | guardados | `eidos nxm --register`, que `install.sh` ejecuta por ti, escribe `~/.local/share/applications/eidos-nxm.desktop` y lo convierte en el manejador de `nxm://` mediante `xdg-mime`, para que el botón Mod Manager Download del sitio entregue su enlace a Eidos. El paquete de Arch instala la misma entrada para todo el sistema. |
| Masterlists de LOOT | enviadas | `raw.githubusercontent.com/loot/...`, en la primera ordenación con LOOT de un juego y cada vez que pides una actualización. No se envía nada tuyo. [Declaración de privacidad de GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Runtimes de herramientas | enviados | Solo cuando instalas los prerrequisitos de una herramienta, y solo para lo que el paquete de versión no traía (el archivo único `eidos-linux` y una compilación desde el código fuente no traen nada): el runtime de .NET 10 desde `builds.dotnet.microsoft.com` y los instaladores de Visual C++ y .NET 8 desde `download.visualstudio.microsoft.com`, cada uno rechazado salvo que coincida con el SHA-256 integrado en Eidos; el SDK de .NET 10, siempre desde `builds.dotnet.microsoft.com` y comprobado del mismo modo; y `winetricks` para los demás prerrequisitos (.NET Framework 4.8, XACT, .NET 6 y 7), que descarga lo que instala desde Microsoft y los demás servidores que usa winetricks. [Declaración de privacidad de Microsoft](https://www.microsoft.com/en-us/privacy/privacystatement) |
| Registros de sesión | guardados | `~/.local/share/Colony/Eidos/logs/`, modo 0600: diez sesiones por instancia, borradas pasados 30 días. Tu carpeta personal se escribe como `~` y tu nombre de usuario como `<user>`, así que un registro se puede pegar tal cual en una incidencia. Nunca salen de tu máquina salvo que los envíes tú. |
| Registros de ejecución | guardados | `<instance>/logs/sessions/`: por cada ejecución del juego o de una herramienta, el perfil, los mods activados con sus versiones y sus ids de archivo de Nexus, el orden de plugins, una suma de comprobación de cada INI del perfil, las versiones del juego y de Eidos, el código de salida y las partidas que creó la ejecución. Se conservan los 50 más recientes, `eidos sessions` los lee, y `eidos pack` los deja fuera. Se quedan en tu máquina. |
| Informes de actualización | guardados | `<instance>/logs/updates/<mod>.json`: lo que cambió en la carpeta de ese mod la última actualización o Replace. `eidos pack` los deja fuera. |
| Accesos directos | guardados | `install.sh` escribe `eidos.desktop` y sus iconos bajo `~/.local/share`; un acceso directo de herramienta o de perfil que crees va a `~/.local/share/applications`. |
| Notificaciones de escritorio | ninguno de los dos | Desactivadas por defecto. Cuando están activadas, van al servicio de notificaciones de tu escritorio mediante D-Bus (`org.freedesktop.Notifications`) y nombran el trabajo que terminó. |
| Enlaces que abres | ninguno de los dos | Las páginas de mods y otros enlaces se abren en tu propio navegador mediante `xdg-open`. |
| Extensiones | ninguno de los dos | Las [extensiones](docs/guide/extensions.md) que instalas se ejecutan como programas propios en tu máquina. Esta tabla no cubre lo que hacen. |

## Licencia

El código original de Eidos está bajo GPL-3.0-or-later; consulta
[LICENSE](../../../LICENSE). Estas partes están bajo GPL-3.0 sin la opción «or
later»:

- las traducciones de scripts OMOD de `eidos-install`; consulta sus
  [créditos originales](../../../crates/eidos-install/src/install/omod/known_handlers/UPSTREAM.md);
- el programa auxiliar `eidos-nif-preview`, construido sobre la biblioteca nifly
  incluida; consulta las [licencias y los créditos de sus componentes](../../../crates/eidos-nif-preview/UPSTREAM.md);
- los crates `esplugin` y `libloadorder` que enlaza el código del orden de carga,
  que declaran `GPL-3.0`.

Los demás crates de Rust de los binarios conservan sus propias licencias (MIT,
Apache-2.0, BSD y similares). El paquete de versión incluye sus avisos en
`licenses/crates/`, con un índice de cada crate y su licencia.

Los binarios incluyen además ocho de las DLL redistribuibles de DirectX de la
propia Microsoft (`d3dcompiler_47`, `d3dcompiler_43`, `d3dx9_43` y `d3dx11_43`,
de 32 y 64 bits), guardadas comprimidas con gzip (7,9 MB en lugar de 17,9 MB).
Eidos las descomprime en el prefijo del juego cuando un mod o una herramienta
las necesita. Siguen bajo los términos de redistribución de Microsoft; consulta
su [procedencia](../../../crates/eidos-gamefeatures/assets/PROVENANCE.md).

El paquete de versión trae además, bajo `runtimes/`, los instaladores de Visual C++
2015-2022 de Microsoft, el instalador de .NET 8 Desktop Runtime y el zip del runtime
de .NET 10, tal como los publica Microsoft. Sus términos están en
`licenses/microsoft-runtimes/` (`vc_redist.txt`, `dotnet.txt`).

### Créditos

- [ModOrganizer2](https://github.com/ModOrganizer2/modorganizer) y
  [usvfs](https://github.com/ModOrganizer2/usvfs): Eidos sigue su
  comportamiento, y su compatibilidad con MO2 se comprobó contra su código
  fuente
- [LOOT](https://loot.github.io/): el motor de ordenación, mediante libloot
- [Fluorine-Manager](https://github.com/SulfurNitride/Fluorine-Manager),
  [Limo](https://github.com/limo-app/limo) y los demás gestores de Linux:
  [project/landscape.md](../../../docs/project/landscape.md) compara Eidos con
  cada uno de ellos
