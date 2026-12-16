<!-- eidos-i18n: source=README.md sha=38e5a9b2ca920843d915c64d86cd6b89d8719221 -->

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/brand/png/eidos-logo-1024.png">
  <img src="../../../assets/brand/png/eidos-logo-light-1024.png" alt="Logo do Eidos: um E com barras quebradas ao lado de um losango vazado" width="280">
</picture>

# Eidos

Um gerenciador de mods nativo do Linux que funciona como o
Mod Organizer 2 e nunca escreve na pasta do seu jogo.

[![Latest release](https://img.shields.io/github/v/release/Project-Colony/Eidos?label=release&color=801f2c)](https://github.com/Project-Colony/Eidos/releases/latest)
[![CI](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-801f2c)](../../../LICENSE)
[![Platform: Linux](https://img.shields.io/badge/platform-linux-801f2c)](#instalação)
[![Colony app: system](https://img.shields.io/badge/Colony-system-801f2c)](https://github.com/Project-Colony/Colony)

[Instalação](#instalação) | [Opções de inicialização do Steam](#opções-de-inicialização-do-steam) | [Jogos suportados](#jogos-suportados) | [Documentação](docs/README.md) | [Traduções](#traduções) | [Privacidade](#privacidade) | [Versões](https://github.com/Project-Colony/Eidos/releases)

</div>

No Linux, o Mod Organizer 2 roda pelo Wine. O Limo escreve links na pasta do
jogo, e o Fluorine-Manager monta uma visão dos seus mods que todo programa do
sistema enxerga. O Eidos é um programa nativo que monta uma visão combinada dos
seus mods a cada início: uma montagem FUSE dentro de um espaço de nomes de
montagem que só os processos do jogo enxergam. Nada é copiado para a pasta do
jogo, então uma falha não deixa nada para limpar. O Eidos tem definições de jogo
para Skyrim, Fallout, Oblivion, Morrowind, Starfield e Enderal, e para Stellar
Blade, Stardew Valley, 7 Days to Die e Crimson Desert.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/screenshots/main-window.png">
  <img src="../../../assets/screenshots/main-window-light.png" alt="A janela principal do Eidos numa instância de Skyrim Special Edition. À esquerda: a lista de mods em ordem de prioridade, agrupada sob separadores coloridos chamados Essentials, User Interface e Gameplay, com a linha Overwrite embaixo. À direita: a aba Plugins com a ordem de carga, o índice de mod de cada plugin e um botão Sort with LOOT." width="100%">
</picture>

> [!NOTE]
> O autor joga Skyrim SE pelo Eidos todo dia, com SKSE, preloaders de script
> extender, Creation Club, ordens de carga ordenadas pelo LOOT e saves por
> perfil. É a única família de jogos comprovada em jogo real até agora. Outros
> dez jogos da Bethesda e quatro de outras empresas estão ligados e precisam de
> testadores (veja [Jogos suportados](#jogos-suportados)). Os resultados desses
> jogos vão para o [rastreador de issues](https://github.com/Project-Colony/Eidos/issues).

## Por que o Eidos

- A visão combinada fica num espaço de nomes de montagem privado que só a árvore
  de processos do jogo enxerga. Outros programas, um segundo jogo inclusive,
  veem a pasta real do jogo. Quando o jogo sai ou é morto, ou a máquina perde
  energia, o espaço de nomes some junto com os processos.
- Cada perfil tem os próprios `modlist.txt`, `plugins.txt`, `loadorder.txt`, INIs
  e saves, sobre uma única pasta `mods/` que todos os perfis compartilham. No
  início, os arquivos de plugins e a pasta de saves do perfil são montados por
  bind sobre os caminhos do próprio jogo, então trocar de perfil troca a ordem de
  carga e os saves juntos.
- O Eidos não instala auxiliar setuid nem daemon do sistema, e não precisa de
  `sudo setcap` nem de edição de `/etc/fuse.conf`. O daemon FUSE roda como o seu
  usuário durante um início e sai com o jogo.
- Antes de cada execução o Eidos guarda um instantâneo da ordem de carga. Se uma
  falha danificar o `plugins.txt`, a aba Diagnostics o compara com o instantâneo,
  e *Restore the pre-session order* devolve a ordem antiga. Se o jogo deixar um
  `plugins.txt` com todos os plugins desligados, o Eidos mantém a ordem de carga
  do perfil e mostra o motivo.
- *Test run* inicia o jogo com os mods do perfil, sem mods, ou só com os mods
  selecionados que estão ativados, mais seus masters. Os saves, as mudanças de
  INI, o estado dos plugins, a saída do Overwrite e os logs dessa execução vão
  para `<instance>/test-run/`, e você guarda ou joga fora cada grupo quando o
  jogo sai. Escritas fora disso, como no registro do Wine, não são
  redirecionadas ([Execuções de teste](docs/guide/usage.md#execuções-de-teste)).
- O Eidos indexa as camadas somente leitura uma vez na montagem, então achar um
  arquivo é uma busca por hash em vez de uma verificação em cada pasta de mod.
  Numa instância real de Skyrim SE jogada normalmente, isso levou o carregamento
  de um save de cerca de 20 segundos para 6 ou 7, e as varreduras de diretório de
  uma sessão de 5,6 milhões para 335 mil
  ([internals/performance.md](../../../docs/internals/performance.md), em inglês).

### Como ele se compara

| | Eidos | MO2 via Wine | Fluorine-Manager | Limo / implantadores de links |
|---|---|---|---|---|
| Gerenciador roda nativamente | sim | não, um app do Windows no Wine | sim (port em Qt) | sim |
| Pasta do jogo intocada | sim, sempre | sim | sim | não, links são escritos nela |
| Visão combinada visível para | só o jogo | só o jogo | o sistema inteiro | n/a |
| Limpeza após falha necessária | nenhuma | nenhuma | recuperação de montagem velha | remoção manual da implantação |
| Mods root (ENB, preloaders) | sim, nativamente | plugin necessário | plugin necessário | parcial |
| Privilégios necessários | nenhum | nenhum | edição de `/etc/fuse.conf` | nenhum |

[project/landscape.md](../../../docs/project/landscape.md) (em inglês) tem uma
tabela mais longa com cada abordagem no Linux.

## Funciona como o Mod Organizer 2

A janela principal tem o layout de dois painéis do MO2. A lista de mods à
esquerda está em ordem de prioridade: um mod mais abaixo na lista vence seus
conflitos de arquivos contra os mods acima dele. A linha Overwrite embaixo vence
todos eles. Ela guarda os arquivos que o jogo e as suas ferramentas escrevem pela
visão combinada. O painel da direita tem a aba Plugins com a ordem de carga, e
as abas Data, Conflicts, Overwrite, Archives, Saves, Downloads e Diagnostics.
Perfis, separadores, categorias e o assistente do primeiro início funcionam como
no MO2.

O Eidos lê e escreve os próprios arquivos do MO2, então uma configuração do MO2
vem junto:

- Uma lista do Wabbajack instalada com CLF3 ou Jackify, ou outra instância do
  MO2, abre como uma instância portátil do Eidos. O Eidos lê a pasta `mods/`
  dela, cada `profiles/<name>/modlist.txt` e as listas de plugins, e mantém o
  `ModOrganizer.ini` dela.
- O Eidos edita o `meta.ini` de um mod no lugar e mantém byte a byte cada chave
  que não muda, então a versão, o id do Nexus, a categoria e o endosso vindos do
  MO2 voltam inalterados.
- Um arquivo oculto recebe o sufixo `.mohidden` do MO2, o catálogo de categorias
  é o `categories.dat` e o `nexuscatmap.dat` do MO2, e cada download do Nexus
  recebe um arquivo `.meta` no formato do MO2 ao lado dele.
- *Import from MO2*, no menu de perfis, assume a ordem de mods e a ordem de carga
  de um perfil do MO2 (`eidos import <game> <mo2-profile>` num terminal).
  *Import from ModOrganizer.ini*, no diálogo Executables, adiciona as ferramentas
  de uma lista do Wabbajack ou de uma instância do MO2
  (`eidos tool <game> import-mo2 --write`). `eidos export` grava o formato CSV do
  MO2.

## Um início, passo a passo

```mermaid
flowchart TB
    accTitle: Como funciona um início pelo Eidos
    accDescr: A loja inicia o eidos-gui, que executa o eidos play. O eidos play cria um espaço de nomes de montagem privado com uma união FUSE do Overwrite, dos mods e da própria pasta Data do jogo, montada no caminho Data do jogo. O jogo lê a visão combinada e as escritas dele caem no Overwrite. Outros programas veem só a pasta real do jogo, que nunca é escrita.

    STORE["Steam, Heroic ou Legendary<br/>eidos-gui %command% ou wrapper"]
    GUI["eidos-gui<br/>a janela, não monta nada"]
    CLI["eidos play<br/>monta, executa o jogo, desmonta"]

    subgraph NS["Espaço de nomes de montagem privado, um por início"]
        subgraph STACK["União Data, camada mais alta primeiro"]
            OW["Overwrite<br/>a camada gravável"]
            MODS["Mods ativados<br/>por prioridade, o de cima vence"]
            BASE["Data do jogo<br/>camada mais baixa"]
        end
        VIEW["Visão combinada<br/>FUSE, no próprio caminho Data do jogo"]
        GAME["O Proton e o jogo"]
    end

    DISK[("Pasta do jogo no disco<br/>nunca escrita")]
    OTHER["Outros programas<br/>gerenciador de arquivos, backups, um segundo jogo"]

    STORE --> GUI
    GUI -->|Run| CLI
    CLI -->|cria| NS
    OW ~~~ MODS ~~~ BASE
    STACK --> VIEW
    VIEW -->|servida a| GAME
    GAME -.->|arquivos novos e alterados| OW
    DISK -.->|montagem bind| BASE
    OTHER -->|veem só| DISK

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

As caixas cor de vinho são partes do Eidos. O Overwrite, com a borda cor de
cobre, é a única camada gravável.

1. A loja inicia o `eidos-gui` com o comando do jogo: o Steam pela opção de
   inicialização do jogo, o Heroic ou o Legendary pelo Eidos definido como
   wrapper do jogo. Nada está montado ainda.
2. *Run* inicia o `eidos play`, que cria um espaço de nomes de montagem privado.
3. Dentro dele, o `eidos play` monta por bind a pasta Data real do jogo na
   instância como a camada mais baixa e monta a visão combinada no próprio
   caminho Data do jogo: os mods ativados acima da pasta Data em ordem de
   prioridade, e o Overwrite no topo como a única camada gravável.
4. Os saves e os arquivos de plugins do perfil são montados por bind sobre os
   caminhos do jogo. Uma segunda união cobre a raiz do jogo quando mods root
   precisam dela.
5. O Proton e o jogo iniciam dentro do espaço de nomes, a partir do comando que a
   loja passou. O Eidos nunca inicia o jogo com o Proton por conta própria.
   Quando o jogo sai, o espaço de nomes e as montagens dele vão junto.

[internals/architecture.md](../../../docs/internals/architecture.md) (em inglês)
explica o design e por que ele usa FUSE.

## O que ele faz

<table>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/conflicts-pane.png" width="100%" alt="Aba Conflicts: os sete mods em conflito, com quantos dos seus arquivos disputados cada um vence, depois os oito arquivos de textura disputados do mod selecionado, Skyrim 202X, cada um marcado como vencido por ele ou perdido para Cathedral Landscapes ou Majestic Mountains, e um conflito dentro de um arquivo compactado com o vencedor"><br><sub>Conflicts: cada arquivo disputado e o mod que o vence</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/executables-dialog.png" width="100%" alt="O diálogo Executables com o DynDOLOD selecionado: o caminho dele, os pré-requisitos com três DLLs incluídas no Eidos e o .NET 10 não encontrado, Capture output into deixado no Overwrite, e os botões Pin to top, Hide from picker e Desktop shortcut"><br><sub>Executables: os pré-requisitos de uma ferramenta e para onde vai a saída dela</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/data-pane.png" width="100%" alt="Aba Data: a pasta Data combinada como árvore, com o mod ou o Overwrite que fornece cada pasta e arquivo, e botões Reveal, View e Hide em cada linha"><br><sub>Data: a visão combinada como árvore, e o mod de onde vem cada arquivo</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/diagnostics-pane.png" width="100%" alt="Aba Diagnostics sem nenhum problema encontrado: cartões para os arquivos do jogo com um botão Freeze this version, o tamanho da janela, o passthrough do FUSE, nove plugins cujos limites de registros não puderam ser verificados, masters, arquivos gerados deixados no Overwrite, a versão do Proton com um botão Rebuild prefix, um arquivo compactado que nenhum plugin carrega, e os oito plugins do script extender que carregaram"><br><sub>Diagnostics: o que é verificado antes e depois de uma execução</sub></td>
  </tr>
  <tr>
    <td colspan="2" valign="top"><img src="../../../assets/screenshots/fomod-installer-top.jpg" width="100%" alt="Um instalador FOMOD no passo 1 de 2: uma escolha de texturas 1K, 2K ou 4K, dois extras opcionais, uma imagem de prévia da opção selecionada e a descrição dela"><br><sub>Um instalador FOMOD, com a imagem e a descrição da opção</sub></td>
  </tr>
</table>

### Mods e plugins

- O Eidos instala arquivos compactados simples, assistentes FOMOD, pacotes BAIN
  do Wrye Bash, contêineres OMOD com scripts OBMM suportados, e qualquer outra
  coisa por um seletor manual. Reinstalar ou atualizar um mod FOMOD abre o
  assistente com as respostas da última instalação.
- Mods root (preloaders de script extender, ENB, Engine Fixes) funcionam sem
  plugin Root Builder.
- A ordem de carga tem a ordenação do LOOT embutida, índices de mods como o jogo
  os calcula, avisos de masters faltando, e o seu conteúdo de DLC e Creation Club
  como linhas não gerenciadas. Plugins que o LOOT marca como sujos são limpos pelo
  QuickAutoClean do xEdit num mod `Cleaned plugins`, nunca no lugar.
- Ctrl+Z e Ctrl+Shift+Z desfazem e refazem mudanças na lista de mods e na ordem
  de carga. Em saves de Skyrim e Fallout 4, desativar ou remover um mod que um dos
  três saves mais novos do perfil usa pergunta antes e nomeia os plugins.

As colunas, os filtros e os gestos de mouse da lista de mods estão em
[usage.md](docs/guide/usage.md#a-lista-de-mods), e cada aba da janela em
[As abas](docs/guide/usage.md#as-abas).

### Instâncias e perfis

- Uma instância é global, guardada em `~/.local/share/Colony/Eidos/instances/`,
  ou portátil: uma pasta autocontida que você pode pôr em qualquer lugar e mover,
  como as instâncias portáteis do MO2. A janela, o início pelo Steam e todo
  comando da CLI usam a que você usou por último, e todo comando aceita a pasta de
  uma instância no lugar de um identificador de jogo
  ([usage.md](docs/guide/usage.md#instâncias-global-e-portátil)).
- Os saves pertencem ao perfil. Em saves de Skyrim e Fallout 4, o Eidos compara
  cada save com os seus plugins atuais e mostra um botão que ativa o que ele
  precisa. Depois de toda sessão, os saves mais novos são copiados de volta para
  o prefixo para o Steam Cloud.
- Uma instância pode executar o jogo a partir de uma cópia da pasta dele: a cópia
  própria de uma lista do Wabbajack, ou a que *Freeze this version* faz, então
  uma atualização da loja não muda os arquivos que o jogo executa
  ([usage.md](docs/guide/usage.md#arquivos-do-jogo-a-instalação-da-loja-ou-uma-cópia)).
- Um perfil pode carregar variáveis de inicialização e wrappers para as execuções
  do jogo e das ferramentas dele, e *Backups* guarda pontos de restauração da
  lista de mods, da ordem de carga e dos INIs dele. `eidos sessions` lista as
  execuções registradas e compara uma com o estado atual.
- O Eidos 1.18.4 e anteriores guardavam os arquivos em `~/.config/eidos/`,
  `~/.local/share/eidos/` e `~/.local/state/`. O primeiro início de uma versão
  mais nova os leva para as pastas da Colony listadas em
  [Privacidade](#privacidade)
  ([internals/paths.md](../../../docs/internals/paths.md#moving-off-the-old-layout), em inglês).

### Nexus

- Entrar no Nexus, pelo seu navegador, permite ao Eidos receber os links Mod
  Manager Download do site, verificar atualizações e mostrar autores.
  `eidos nxm --register`, que o `install.sh` roda para você, torna o Eidos o
  manipulador de `nxm://`.
- Uma atualização segue a cadeia de sucessores que o autor definiu no Nexus e
  substitui a pasta do mod pelo arquivo novo, com um backup da antiga oferecido.
  O mod mantém a prioridade e o estado ativado, e as respostas do FOMOD guardadas
  na instalação são repetidas.
- As coleções são instaladas a partir das receitas, com progresso retomável e um
  relatório dos passos que o Eidos não suporta. Numa conta gratuita, o Eidos abre
  a página do Nexus de cada arquivo obrigatório que falta, uma por vez, e você
  clica no botão de download da página
  ([usage.md](docs/guide/usage.md#instalar-uma-coleção-do-nexus)).
- O *modo Offline* (Preferences, Nexus) interrompe o acesso ao Nexus e a
  verificação diária de versões.

### Ferramentas

- xEdit, BodySlide, DynDOLOD e outras ferramentas de modding rodam pela visão
  combinada dentro do prefixo Wine do jogo (o prefixo do Proton do Steam, ou o
  que o Heroic preparou). O que elas escrevem cai no Overwrite, e *Create mod...*
  move isso para um mod novo.
- Para o Skyrim SE, o Eidos acha SSEEdit, SSEEdit QuickAutoClean, PGPatcher,
  Pandora, Nemesis, FNIS, BodySlide, DynDOLOD, TexGen, xLODGen, Synthesis e
  BethINI Pie na pasta do jogo, dentro de um mod ou na pasta de ferramentas que
  você mantém ao lado dos seus jogos, cada um com os runtimes de que precisa. Os
  outros jogos têm a própria lista.
- Nada é baixado até você instalar os pré-requisitos de uma ferramenta. O pacote
  de versão traz os instaladores do Visual C++ 2015-2022 e do .NET 8 Desktop
  Runtime da Microsoft e o runtime .NET 10. Sem o pacote, o Eidos baixa os mesmos
  arquivos da Microsoft e confere cada um contra o SHA-256 embutido no Eidos.

[guide/tools.md](docs/guide/tools.md) cobre a configuração, os runtimes e a saída
de cada ferramenta.

### Diagnostics

A aba Diagnostics lista masters faltando, arquivos compactados que nenhum plugin
carrega, deriva da lista de mods e uma ordem de carga danificada, e depois de uma
execução, os plugins que o log do script extender lista como carregados. Outros
cartões verificam o script extender contra a versão do jogo, a opção de
inicialização do Steam, a versão do Proton, `PROTON_ENABLE_NVAPI` para o DLSS,
`enblocal.ini`, `vm.max_map_count` e o log de falha da última sessão;
[troubleshooting.md](docs/guide/troubleshooting.md#cartões-health) lista cada
cartão.

*Find the mod behind a problem* repete execuções de teste com metade dos
suspeitos por vez, então 200 suspeitos levam cerca de 8 execuções
([usage.md](docs/guide/usage.md#encontrar-o-mod-por-trás-de-um-problema)).
`eidos check <instance> [--json]` executa as verificações que não precisam de
janela e sai com 1 quando acha um problema. *Copy report* copia um relatório com a
sua pasta pessoal escrita como `~` e o seu nome de usuário como `<user>`, e
*Save tree* na aba Data grava a árvore Data combinada com a origem de cada
arquivo, ocultada do mesmo jeito.

## Jogos suportados

| Jogo | Estado | Notas |
|---|---|---|
| Skyrim Special Edition e Anniversary Edition | jogado todo dia | SKSE, preloaders, Creation Club, LOOT |
| Fallout 4 | ligado de ponta a ponta, precisa de testadores | F4SE trocado automaticamente, invalidação de arquivos, ordem de carga com asterisco, LOOT, saves `.fos` ([guide/fallout4.md](docs/guide/fallout4.md)) |
| Skyrim LE, Skyrim VR, Enderal SE, Fallout 4 VR, Starfield | ligado, precisa de testadores | |
| Fallout 3, Fallout NV, Oblivion, Morrowind | ligado, precisa de testadores | o jogo ordena os plugins pela data dos arquivos; o Eidos define as datas só dentro da montagem, uma ordem por perfil |
| Stellar Blade | ligado, precisa de testadores | mods Unreal `.pak` em `~mods` |
| Stardew Valley | ligado, precisa de testadores | mods SMAPI, com o SMAPI instalado à parte; só a versão Windows, pelo Proton |
| 7 Days to Die | ligado, precisa de testadores | pastas `Mods/` ao lado do jogo |
| Crimson Desert | ligado, precisa de testadores | só mods de código (ASI, ReShade, DLLs de loader em `bin64`); mods de dados PAZ não são suportados |

Um jogo é um único arquivo TOML, e o seu pode ir em
`~/.config/Colony/Eidos/games/` sem recompilar
([internals/adding-games.md](../../../docs/internals/adding-games.md), em inglês).

## Instalação

Você precisa de:

- Linux x86_64. Os binários das versões exigem glibc 2.39 ou mais recente.
- FUSE 3: `fusermount3` no seu `PATH` e um `/dev/fuse` que o seu usuário possa
  abrir.
- Um binário do 7-Zip (`7z`, `7zz` ou `7za`) para os arquivos de mods.
- Um jogo do Proton que a loja já tenha iniciado uma vez, para que o prefixo Wine
  dele exista. O Eidos detecta a cópia Steam de todo jogo em
  [Jogos suportados](#jogos-suportados). Ele também detecta as cópias GOG e Epic
  do Skyrim SE, as cópias Epic do Fallout 3 e do Fallout: New Vegas e a cópia GOG
  do Stardew Valley, que rodam pelo Heroic ou pelo Legendary.
- Espaços de nomes de usuário sem privilégios. Quando uma configuração do kernel
  os bloqueia (`kernel.unprivileged_userns_clone=0`, `user.max_user_namespaces=0`,
  ou `kernel.apparmor_restrict_unprivileged_userns=1` do AppArmor), o erro do
  início a nomeia e dá o comando `sudo sysctl` que a muda.

Depois:

1. Instale o Eidos pela Colony, ou baixe `eidos-linux-bundle.tar.gz` da
   [versão mais recente](https://github.com/Project-Colony/Eidos/releases/latest),
   descompacte e execute `./install.sh` (veja
   [Download direto do binário](#download-direto-do-binário)).
2. No Steam, clique com o botão direito no jogo, abra Propriedades e defina as
   Opções de inicialização dele como o caminho absoluto do Eidos seguido de
   `%command%`, como na tabela abaixo.
3. Aperte Jogar. O Eidos abre na instância desse jogo. Instale mods, ordene com o
   LOOT e aperte *Run* para iniciar o jogo pela visão combinada.

| Configuração | Opção de inicialização ou wrapper | Guia |
|---|---|---|
| Colony | `~/.local/share/Colony/apps/Eidos/eidos-linux %command%` | [Via Colony](docs/guide/install.md#via-colony) |
| Pacote de versão | `~/.local/bin/eidos-gui %command%`, ou `/usr/local/bin/eidos-gui %command%` depois de `./install.sh --system` | [Um pacote de versão](docs/guide/install.md#um-pacote-de-versão) |
| Pacote do Arch | `/usr/bin/eidos-gui %command%` | [Arch](docs/guide/install.md#arch) |
| Compilação a partir do código com `just install` | `~/.local/bin/eidos-gui %command%` | [A partir do código](docs/guide/install.md#a-partir-do-código) |
| Heroic, para as cópias GOG e Epic acima | Nas configurações do jogo no Heroic, um wrapper com o caminho absoluto do `eidos-gui` (ou do `eidos-linux`) como executável e sem argumentos | [Iniciar o jogo](docs/guide/usage.md#iniciar-o-jogo) |
| Legendary sozinho | `wrapper =` e o caminho absoluto do `eidos-gui` (ou do `eidos-linux`) na seção `[<app>]` do jogo em `~/.config/legendary/config.ini`, ou em `[default]` | [Iniciar o jogo](docs/guide/usage.md#iniciar-o-jogo) |

### Via Colony (recomendado)

Procure Eidos na [Colony](https://github.com/Project-Colony/Colony) e instale. As
atualizações chegam pelo lançador. A Colony instala um único arquivo,
`eidos-linux`: a janela, e também a linha de comando `eidos` quando ele é chamado
por um link chamado `eidos`. Esse arquivo não traz nem o programa auxiliar de
prévia de modelos NIF nem os runtimes da Microsoft do pacote de versão. Sem o
auxiliar, o painel de prévia mostra um aviso e todo o resto funciona, e o Eidos
baixa um runtime da Microsoft quando você instala os pré-requisitos de uma
ferramenta. [install.md](docs/guide/install.md#via-colony) explica o link `eidos`
e o manipulador de downloads do Nexus.

### Arch Linux

O Eidos não está no AUR. A partir de um clone deste repositório, o PKGBUILD
compila o `main` atual como o pacote `eidos-git`:

```bash
cd packaging && makepkg -si
```

Ele instala `eidos`, `eidos-gui`, `eidos-nif-preview`, `eidos-fuse` e
`eidos-launch` em `/usr/bin`, com um manipulador `nxm://` para todo o sistema,
uma entrada da área de trabalho e os ícones, e depende de `fuse3`, `7zip` e
`xdg-utils`. Ele não traz pasta `runtimes/`, então os runtimes da Microsoft são
baixados quando uma ferramenta precisa deles. Para atualizar, execute
`makepkg -si` de novo.

### Download direto do binário

Baixe um arquivo da
[versão mais recente](https://github.com/Project-Colony/Eidos/releases/latest):

| Arquivo | O que é |
|---|---|
| `eidos-linux` | o programa inteiro num único arquivo, como a Colony o instala |
| `eidos-linux-bundle.tar.gz` | `eidos`, `eidos-gui`, o programa auxiliar de prévia de NIF, os instaladores do Visual C++ 2015-2022 e do .NET 8 Desktop Runtime e o runtime .NET 10, ícones, avisos de licença e um instalador que registra a entrada da área de trabalho e o manipulador de downloads do Nexus |

Verifique o download antes, como mostra a
[Política de assinatura de código](#política-de-assinatura-de-código), e depois:

```bash
tar xzf eidos-linux-bundle.tar.gz
cd eidos-linux-bundle
./install.sh
```

O instalador põe os binários em `~/.local/bin` sem sudo e copia o `runtimes/` do
pacote para `~/.local/share/Colony/Eidos/runtimes`. As opções dele (`--system`,
`--bindir DIR`, `--from DIR`, e `--cap` para o passthrough experimental do FUSE)
estão em [install.md](docs/guide/install.md#um-pacote-de-versão).

O Eidos não se atualiza sozinho. Para atualizar, execute o `install.sh` do pacote
novo ([Atualizar](docs/guide/install.md#atualizar) tem os outros caminhos). Quando
sai uma versão mais nova, um link para as notas dela aparece depois de Help na
barra de menus; a linha Verificação de versões em [Privacidade](#privacidade) diz
quando o Eidos verifica.

### Compilar a partir do código

```bash
git clone https://github.com/Project-Colony/Eidos && cd Eidos
just build
just install
```

Exige Rust 1.100 ou mais recente, mais `just`, CMake 3.20+ e um compilador C++17
para o programa auxiliar de prévia de NIF. `just build` usa o perfil release, com
uma unidade de geração de código e LTO completo (fat), e `just profile=dev build`
compila mais rápido. [install.md](docs/guide/install.md#a-partir-do-código) tem os
tempos de compilação, os tamanhos dos binários e os comandos sem `just`.

### Opções de inicialização do Steam

O Eidos roda como o comando de inicialização do jogo, e é assim que ele monta
antes de o jogo começar. A maioria das configurações só precisa desta linha:

```
~/.local/bin/eidos-gui %command%
```

> [!IMPORTANT]
> O Steam não lê o seu `PATH`. Escreva o caminho absoluto da sua instalação, como
> a tabela em [Instalação](#instalação) o lista. Pela Colony ele é
> `~/.local/share/Colony/apps/Eidos/eidos-linux`.

Se você abre o Eidos por conta própria em vez de apertar Jogar, *Run* passa o
jogo para a loja dele: executa `steam -applaunch <appid>`, abre um link
`heroic://launch` ou executa `legendary launch <app>`. A loja então aplica a opção
de inicialização ou o wrapper e inicia o Eidos de novo, e você clica em *Run*
nessa janela. Quando a configuração da loja falta, *Run* não inicia nada e mostra
qual configuração adicionar. Com *Start the game at once when a store opens Eidos*
(Preferences, desligado por padrão), o Eidos executa as verificações do
Diagnostics e inicia o jogo sem mostrar a janela quando nada precisa de atenção.

As variáveis de ambiente vão na frente dessa linha. Você pode combiná-las.

| Para ter | Ponha na frente da linha |
|---|---|
| DLSS com o Community Shaders | `PROTON_ENABLE_NVAPI=1`. Sem ela o DLSS não inicia e nenhum erro aparece; a lista completa está em [guide/graphics.md](docs/guide/graphics.md) |
| um contador de FPS na tela | `DXVK_HUD=fps` |
| interpolação de quadros no nível do driver, sem nenhum mod (RTX 40/50) | `NVPRESENT_ENABLE_SMOOTH_MOTION=1`, nunca junto com a geração de quadros do próprio Community Shaders |
| logs detalhados para um relatório de bug | `EIDOS_LOG=debug` (os logs de sessão caem em `~/.local/share/Colony/Eidos/logs/`) |
| este início preso a uma instância portátil | `EIDOS_INSTANCE=/path/to/folder`. Sem ela o Eidos abre a instância que você usou por último |
| a janela por um início com *Start the game at once* ligado | `EIDOS_WINDOW=1` |

Para o Community Shaders com DLSS e geração de quadros, a linha fica assim:

```
PROTON_ENABLE_NVAPI=1 ~/.local/bin/eidos-gui %command%
```

As mesmas variáveis podem ir nas variáveis de inicialização de um perfil, o que
as mantém por perfil e as aplica também às execuções de ferramentas
([usage.md](docs/guide/usage.md#variáveis-e-wrappers-por-perfil)). As chaves de
depuração da montagem (`EIDOS_FUSE_STATS`, `EIDOS_FUSE_THREADS`,
`EIDOS_FUSE_TRACE`, e as chaves de bissecção de cache e índice) estão em
[troubleshooting.md](docs/guide/troubleshooting.md#diagnosticando-o-vfs), e
[Por que o passthrough vem desligado](docs/guide/troubleshooting.md#por-que-o-passthrough-vem-desligado)
cobre `EIDOS_FUSE_PASSTHROUGH`.

## Documentação

Tudo está em [docs/](../../), indexado por quem lê em
[docs/README.md](docs/README.md). As páginas de que a maioria das pessoas precisa:

| Documento | O que cobre |
|---|---|
| [guide/install.md](docs/guide/install.md) | colocar o Eidos na sua máquina e apontar o Steam para ele |
| [guide/usage.md](docs/guide/usage.md) | a CLI e a interface gráfica, de ponta a ponta |
| [guide/tools.md](docs/guide/tools.md) | xEdit, BodySlide, DynDOLOD: como adicioná-los, e os runtimes que o nome deles seleciona |
| [guide/fallout4.md](docs/guide/fallout4.md) | Fallout 4: por que ele não precisa de truque no início, os ramos de versão, a falha dos destroços de armas na NVIDIA |
| [guide/graphics.md](docs/guide/graphics.md) | Community Shaders, DLSS e geração de quadros: a opção de inicialização, e as configurações que os desligam sem erro |
| [guide/troubleshooting.md](docs/guide/troubleshooting.md) | quando algo parece errado: chaves, contadores, problemas conhecidos |

[SECURITY.md](../../../SECURITY.md) (em inglês) tem a política de segurança e
como relatar uma vulnerabilidade.

## Traduções

As páginas de que um jogador precisa são traduzidas para 15 idiomas. O inglês é a
referência: quando uma tradução discorda dele, o arquivo em inglês está certo.

[Français](../fr/README.md) | [Русский](../ru/README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | [Português (BR)](README.md) | [简体中文](../zh-CN/README.md) | [Polski](../pl/README.md) | [Italiano](../it/README.md) | [Українська](../uk/README.md) | [日本語](../ja/README.md) | [繁體中文](../zh-TW/README.md) | [Čeština](../cs/README.md) | [한국어](../ko/README.md) | [Türkçe](../tr/README.md) | [Nederlands](../nl/README.md)

Todo o resto está em inglês: `docs/internals/`, `docs/project/`, `CHANGELOG.md` e
`SECURITY.md`. Cada tradução carrega o hash do arquivo em inglês do qual foi
feita, e a CI falha até que uma tradução desatualizada seja atualizada e
recarimbada ([internals/contributing.md](../../../docs/internals/contributing.md#build-and-test), em inglês).

## Política de assinatura de código

Todo arquivo de uma versão é assinado pela organização Project Colony na CI,
nunca na máquina de um desenvolvedor. Ao lado de cada arquivo, na página da
versão:

| Arquivo | O que é |
|---|---|
| `<asset>.sig` | uma assinatura ed25519 sobre o arquivo, feita com a chave de versões da organização |
| `<asset>.meta` | três linhas que ligam o arquivo ao seu nome, ao seu sha256 e à versão |
| `<asset>.meta.sig` | uma assinatura ed25519 sobre o `.meta` |

A chave privada é um segredo da organização, usado apenas pelo
[fluxo de trabalho sign-and-publish](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/.github/workflows/sign-and-publish.yml)
compartilhado, num job que não compila nada; os jobs que compilam o Eidos nunca
a veem. A Colony confere os três arquivos antes de instalar ou atualizar o
Eidos, e recusa uma versão mais antiga que a instalada. Para conferir um
download você mesmo com o OpenSSL 3 (os mesmos comandos servem para todo
arquivo):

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

Como as versões são compiladas, assinadas e publicadas:
[design/releases.md](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/design/releases.md#5-signing)
(em inglês).

## Privacidade

O Eidos não envia telemetria, nem estatísticas de uso, nem relatórios de falha. Ele só se
conecta aos servidores desta tabela, e só para a ação indicada ali. O modo Offline
(Preferences, Nexus) interrompe toda conexão com o Nexus e a verificação diária de versões.

| Dado | Guardado ou enviado | Onde, e por quê |
|---|---|---|
| Preferências, lista de instâncias, definições de jogos e manifestos de extensões | guardado | `~/.config/Colony/Eidos/` |
| Instâncias, runtimes de ferramentas, logs de sessão | guardado | `~/.local/share/Colony/Eidos/`, ou a pasta que você escolheu para uma instância portátil |
| Masterlists do LOOT | guardado | `~/.cache/Colony/Eidos/loot/` |
| Verificação de versões | enviado | Ao iniciar, no máximo uma vez por dia, uma requisição a `api.github.com/repos/Project-Colony/Eidos/releases/latest`. O Eidos lê só a tag da versão e não baixa nada. Vem ligada por padrão e se desliga em Preferences, e é pulada no modo Offline e para uma cópia instalada em `/usr` fora de `/usr/local`, que um gerenciador de pacotes atualiza. [Declaração de privacidade do GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Login no Nexus | enviado | Entrar abre `users.nexusmods.com` no seu navegador, que devolve o resultado a um receptor que o Eidos abre em `127.0.0.1` só para esse login. Depois o Eidos troca esse resultado por tokens em `users.nexusmods.com/oauth/token` e busca as chaves públicas com que o Nexus os assina. [Política de privacidade do Nexus Mods](https://help.nexusmods.com/article/20-privacy-policy) |
| Credenciais do Nexus | guardado | Os tokens de acesso e de renovação, em `~/.config/Colony/Eidos/nexus.ini` com modo 0600. Uma linha `api_key=` escrita ali por um Eidos mais antigo é mantida, mas nunca lida. Você pode apagá-la. |
| Requisições ao Nexus | enviado | `api.nexusmods.com`, quando você usa um recurso do Nexus: o nome da sua conta e o status premium, detalhes de mods e arquivos, verificações de atualização, coleções e links de download. Seus endossos e mods acompanhados são lidos a cada verificação de atualização e gravados quando você clica em Endorse ou Track. Requisitos de mods, descrições e changelogs, e a busca de coleções, vão para `api.nexusmods.com/v2/graphql`. Toda requisição leva o seu token de acesso e identifica o Eidos e a versão dele. |
| Downloads do Nexus | enviado | Os arquivos que você pede, do servidor da CDN do Nexus indicado no link de download, salvos na pasta de downloads da instância com um `.meta` no formato do MO2 ao lado de cada um. |
| Links `nxm://` | guardado | `eidos nxm --register`, que o `install.sh` roda para você, escreve `~/.local/share/applications/eidos-nxm.desktop` e o torna o manipulador de `nxm://` via `xdg-mime`, para que o botão Mod Manager Download do site entregue o link ao Eidos. O pacote do Arch instala a mesma entrada para todo o sistema. |
| Masterlists do LOOT | enviado | `raw.githubusercontent.com/loot/...`, na primeira ordenação do LOOT de um jogo e sempre que você pede uma atualização. Nada seu é enviado. [Declaração de privacidade do GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Runtimes de ferramentas | enviado | Só quando você instala os pré-requisitos de uma ferramenta, e só para o que o pacote de versão não trouxe (o arquivo único `eidos-linux` e uma compilação a partir do código não trazem nada): o runtime .NET 10 de `builds.dotnet.microsoft.com` e os instaladores do Visual C++ e do .NET 8 de `download.visualstudio.microsoft.com`, cada um recusado a menos que bata com o SHA-256 embutido no Eidos; o SDK do .NET 10, sempre de `builds.dotnet.microsoft.com` e conferido do mesmo jeito; e o `winetricks` para os outros pré-requisitos (.NET Framework 4.8, XACT, .NET 6 e 7), que baixa o que instala da Microsoft e dos outros servidores que o winetricks usa. [Declaração de privacidade da Microsoft](https://www.microsoft.com/en-us/privacy/privacystatement) |
| Logs de sessão | guardado | `~/.local/share/Colony/Eidos/logs/`, modo 0600: dez sessões por instância, apagadas depois de 30 dias. Sua pasta pessoal é escrita como `~` e seu nome de usuário como `<user>`, então um log pode ser colado numa issue do jeito que está. Eles nunca saem da sua máquina a menos que você os envie. |
| Registros de execução | guardado | `<instance>/logs/sessions/`: de cada execução de jogo ou ferramenta, o perfil, os mods ativados com suas versões e ids de arquivo do Nexus, a ordem dos plugins, uma soma de verificação de cada INI do perfil, as versões do jogo e do Eidos, o código de saída e os saves que a execução criou. Os 50 mais novos são mantidos, `eidos sessions` os lê, e `eidos pack` os deixa de fora. Eles ficam na sua máquina. |
| Relatórios de atualização | guardado | `<instance>/logs/updates/<mod>.json`: o que a última atualização ou Replace mudou na pasta desse mod. `eidos pack` os deixa de fora. |
| Atalhos | guardado | O `install.sh` escreve `eidos.desktop` e os ícones dele em `~/.local/share`; um atalho de ferramenta ou de perfil que você cria vai para `~/.local/share/applications`. |
| Notificações da área de trabalho | nenhum dos dois | Desligadas por padrão. Quando ligadas, vão ao serviço de notificações da sua área de trabalho por D-Bus (`org.freedesktop.Notifications`) e nomeiam o trabalho que terminou. |
| Links que você abre | nenhum dos dois | Páginas de mods e outros links abrem no seu próprio navegador via `xdg-open`. |
| Extensões | nenhum dos dois | As [extensões](docs/guide/extensions.md) que você instala rodam como programas próprios na sua máquina. Esta tabela não cobre o que elas fazem. |

## Licença

O código original do Eidos está sob GPL-3.0-or-later; veja [LICENSE](../../../LICENSE).
Estas partes estão sob GPL-3.0 sem a opção "or later":

- as traduções dos scripts OMOD em `eidos-install`; consulte seus
  [créditos originais](../../../crates/eidos-install/src/install/omod/known_handlers/UPSTREAM.md);
- o programa auxiliar `eidos-nif-preview`, construído sobre a biblioteca nifly incluída no
  repositório; consulte as
  [licenças e os créditos de seus componentes](../../../crates/eidos-nif-preview/UPSTREAM.md);
- os crates `esplugin` e `libloadorder` aos quais o código de ordem de carga se liga, que
  declaram `GPL-3.0`.

Os outros crates Rust nos binários mantêm as próprias licenças (MIT, Apache-2.0, BSD e
semelhantes). O pacote de versão traz os avisos deles em `licenses/crates/`, com um índice de
cada crate e sua licença.

Os binários também embutem oito DLLs redistribuíveis do DirectX da própria Microsoft
(`d3dcompiler_47`, `d3dcompiler_43`, `d3dx9_43` e `d3dx11_43`, de 32 e 64 bits), guardadas
compactadas com gzip (7,9 MB em vez de 17,9 MB). O Eidos as descompacta no prefixo do jogo
quando um mod ou uma ferramenta precisa delas. Elas continuam sob os termos de redistribuição
da Microsoft; veja a
[procedência](../../../crates/eidos-gamefeatures/assets/PROVENANCE.md) delas.

O pacote de versão também traz, em `runtimes/`, os instaladores do Visual C++ 2015-2022 da
Microsoft, o instalador do .NET 8 Desktop Runtime e o zip do runtime .NET 10, como a
Microsoft os publica. Os termos deles estão em `licenses/microsoft-runtimes/`
(`vc_redist.txt`, `dotnet.txt`).

### Créditos

- [ModOrganizer2](https://github.com/ModOrganizer2/modorganizer) e
  [usvfs](https://github.com/ModOrganizer2/usvfs): o Eidos segue o comportamento
  deles, e a compatibilidade dele com o MO2 foi conferida contra o código-fonte
  deles
- [LOOT](https://loot.github.io/): o motor de ordenação, via libloot
- [Fluorine-Manager](https://github.com/SulfurNitride/Fluorine-Manager),
  [Limo](https://github.com/limo-app/limo) e os outros gerenciadores para Linux:
  [project/landscape.md](../../../docs/project/landscape.md) (em inglês) compara o
  Eidos com cada um deles
