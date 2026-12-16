<!-- eidos-i18n: source=README.md sha=38e5a9b2ca920843d915c64d86cd6b89d8719221 -->

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/brand/png/eidos-logo-1024.png">
  <img src="../../../assets/brand/png/eidos-logo-light-1024.png" alt="Eidos logosu: kırık çubuklu bir E ve yanında içi boş bir eşkenar dörtgen" width="280">
</picture>

# Eidos

Mod Organizer 2 gibi çalışan ve oyun klasörünüze asla
yazmayan yerel bir Linux mod yöneticisi.

[![Latest release](https://img.shields.io/github/v/release/Project-Colony/Eidos?label=release&color=801f2c)](https://github.com/Project-Colony/Eidos/releases/latest)
[![CI](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Project-Colony/Eidos/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-801f2c)](../../../LICENSE)
[![Platform: Linux](https://img.shields.io/badge/platform-linux-801f2c)](#kurulum)
[![Colony app: system](https://img.shields.io/badge/Colony-system-801f2c)](https://github.com/Project-Colony/Colony)

[Kurulum](#kurulum) | [Steam başlatma seçenekleri](#steam-başlatma-seçenekleri) | [Desteklenen oyunlar](#desteklenen-oyunlar) | [Belgeler](docs/README.md) | [Çeviriler](#çeviriler) | [Gizlilik](#gizlilik) | [Sürümler](https://github.com/Project-Colony/Eidos/releases)

</div>

Linux'ta Mod Organizer 2 Wine altında çalışır. Limo oyun klasörüne bağlantılar
yazar, Fluorine-Manager ise modlarınızın sistemdeki her programın görebildiği bir
görünümünü bağlar. Eidos, her başlatma için modlarınızın birleşik bir görünümünü
kuran yerel bir programdır: yalnızca oyunun süreçlerinin gördüğü bir bağlama ad
alanı içinde bir FUSE bağlaması. Oyun klasörüne hiçbir şey kopyalanmaz, dolayısıyla
bir çökmeden sonra temizlenecek bir şey kalmaz. Eidos'un Skyrim, Fallout, Oblivion,
Morrowind, Starfield ve Enderal için, ayrıca Stellar Blade, Stardew Valley, 7 Days
to Die ve Crimson Desert için oyun tanımları vardır.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../../assets/screenshots/main-window.png">
  <img src="../../../assets/screenshots/main-window-light.png" alt="Bir Skyrim Special Edition örneğinde Eidos ana penceresi. Solda: öncelik sırasındaki mod listesi, Essentials, User Interface ve Gameplay adlı renkli ayraçlar altında gruplanmış, en altta Overwrite satırı. Sağda: yükleme sırasını, her eklentinin mod indeksini ve bir Sort with LOOT düğmesini gösteren Plugins sekmesi." width="100%">
</picture>

> [!NOTE]
> Projenin yazarı Skyrim SE'yi her gün Eidos üzerinden oynuyor: SKSE, script
> extender ön yükleyicileri, Creation Club, LOOT ile sıralanmış yükleme sıraları ve
> profil başına kayıtlarla. Şimdiye dek gerçek oyunda kanıtlanmış tek oyun ailesi
> bu. On Bethesda oyunu daha ve dört oyun daha bağlanmış durumda ve test edenlere
> ihtiyaç duyuyor (bkz. [Desteklenen oyunlar](#desteklenen-oyunlar)). Bu
> oyunlardaki sonuçlar [hata izleyicisine](https://github.com/Project-Colony/Eidos/issues) yazılır.

## Neden Eidos

- Birleşik görünüm, yalnızca oyunun süreç ağacının görebildiği özel bir bağlama
  ad alanında durur. Başka programlar, ikinci bir oyun dahil, gerçek oyun
  klasörünü görür. Oyun çıktığında ya da öldürüldüğünde, ya da makine elektriğini
  yitirdiğinde ad alanı süreçleriyle birlikte gider.
- Her profilin kendi `modlist.txt`, `plugins.txt`, `loadorder.txt` dosyaları,
  INI'leri ve kayıtları vardır; `mods/` klasörü ise tüm profiller arasında
  ortaktır. Başlatmada profilin eklenti dosyaları ve kayıt klasörü oyunun kendi
  yollarının üzerine bind-mount edilir; böylece profil değiştirmek yükleme
  sırasını ve kayıtları birlikte değiştirir.
- Eidos ne setuid yardımcısı ne de sistem artalan süreci kurar; `sudo setcap` ya
  da `/etc/fuse.conf` düzenlemesi de gerektirmez. FUSE daemon'u tek bir başlatma
  için kullanıcınız olarak çalışır ve oyunla birlikte çıkar.
- Eidos her çalıştırmadan önce yükleme sırasının bir anlık görüntüsünü kaydeder.
  Bir çökme `plugins.txt` dosyasını bozarsa Diagnostics sekmesi onu bu anlık
  görüntüyle karşılaştırır ve *Restore the pre-session order* eski sırayı geri
  koyar. Oyun her eklentinin kapalı olduğu bir `plugins.txt` bırakırsa Eidos
  profilin yükleme sırasını korur ve nedenini gösterir.
- *Test run* oyunu profilin modlarıyla, modsuz ya da yalnızca seçili ve açık
  modlar ve onların master'larıyla başlatır. O çalıştırmanın kayıtları, INI
  değişiklikleri, eklenti durumu, Overwrite çıktısı ve günlükleri
  `<instance>/test-run/` içine gider ve oyun kapandığında her grubu tutar ya da
  atarsınız. Bunların dışındaki yazmalar, örneğin Wine kayıt defterine olanlar,
  yönlendirilmez ([Test çalıştırmaları](docs/guide/usage.md#test-çalıştırmaları)).
- Eidos salt okunur katmanları bağlama sırasında bir kez indeksler; bu yüzden bir
  dosyayı bulmak, her mod klasöründe ayrı bir denetim yerine tek bir hash
  aramasıdır. Normal oynanan gerçek bir Skyrim SE örneğinde bu, kayıt yüklemeyi
  yaklaşık 20 saniyeden 6-7 saniyeye, bir oturumdaki klasör taramalarını da 5,6
  milyondan 335 bine indirdi
  ([internals/performance.md](../../../docs/internals/performance.md)).

### Nasıl kıyaslanıyor

| | Eidos | Wine üzerinden MO2 | Fluorine-Manager | Limo / bağlantı dağıtıcıları |
|---|---|---|---|---|
| Yönetici doğal çalışır | evet | hayır, Wine içinde bir Windows uygulaması | evet (Qt portu) | evet |
| Oyun klasörüne dokunulmaz | evet, her zaman | evet | evet | hayır, içine bağlantılar yazılır |
| Birleşik görünümü gören | yalnızca oyun | yalnızca oyun | tüm sistem | yok |
| Çökme sonrası temizlik | gerekmez | gerekmez | eskimiş bağlamayı kurtarma | elle geri alma |
| Root modları (ENB, ön yükleyiciler) | evet, doğal | eklenti gerekir | eklenti gerekir | kısmi |
| Gereken yetkiler | yok | yok | `/etc/fuse.conf` düzenlemesi | yok |

Her Linux yaklaşımını kapsayan daha uzun bir tablo
[project/landscape.md](../../../docs/project/landscape.md) içinde.

## Mod Organizer 2 gibi çalışır

Ana pencere MO2'nin iki bölmeli düzenine sahiptir. Soldaki mod listesi öncelik
sırasındadır: listede daha aşağıdaki bir mod, dosya çakışmalarını üstündeki
modlara karşı kazanır. En alttaki Overwrite satırı hepsine karşı kazanır. Oyunun ve
araçlarınızın birleşik görünüm üzerinden yazdığı dosyaları tutar. Sağ bölmede
yükleme sırasını gösteren Plugins sekmesi ile Data, Conflicts, Overwrite, Archives,
Saves, Downloads ve Diagnostics sekmeleri bulunur. Profiller, ayraçlar, kategoriler
ve ilk başlatma sihirbazı MO2'deki gibi çalışır.

Eidos MO2'nin kendi dosyalarını okur ve yazar, bu yüzden bir MO2 kurulumu olduğu
gibi taşınır:

- CLF3 ya da Jackify ile kurulmuş bir Wabbajack listesi ya da başka bir MO2 örneği,
  taşınabilir bir Eidos örneği olarak açılır. Eidos onun `mods/` klasörünü, her
  `profiles/<name>/modlist.txt` dosyasını ve eklenti listelerini okur ve
  `ModOrganizer.ini` dosyasını korur.
- Eidos bir modun `meta.ini` dosyasını yerinde düzenler ve değiştirmediği her
  anahtarı bayt bayt korur; böylece MO2'den gelen sürüm, Nexus kimliği, kategori
  ve onay (endorsement) bilgisi değişmeden geri gelir.
- Gizli bir dosya MO2'nin `.mohidden` sonekini alır, kategori kataloğu MO2'nin
  `categories.dat` ve `nexuscatmap.dat` dosyalarıdır ve her Nexus indirmesinin
  yanına MO2 biçiminde bir `.meta` dosyası konur.
- Profil menüsündeki *Import from MO2*, bir MO2 profilinin mod sırasını ve yükleme
  sırasını devralır (terminalde `eidos import <game> <mo2-profile>`).
  Executables iletişim kutusundaki *Import from ModOrganizer.ini*, bir Wabbajack
  listesinin ya da MO2 örneğinin araçlarını ekler
  (`eidos tool <game> import-mo2 --write`). `eidos export` MO2'nin CSV biçimini
  yazar.

## Adım adım bir başlatma

```mermaid
flowchart TB
    accTitle: Eidos üzerinden bir başlatmanın işleyişi
    accDescr: Mağaza eidos-gui'yi başlatır, o da eidos play'i çalıştırır. eidos play, oyunun Data yolunda Overwrite, modlar ve oyunun kendi Data klasöründen oluşan bir FUSE birleşimini tutan özel bir bağlama ad alanı kurar. Oyun birleşik görünümü okur ve yazdıkları Overwrite'a iner. Diğer programlar yalnızca hiç yazılmayan gerçek oyun klasörünü görür.

    STORE["Steam, Heroic ya da Legendary<br/>eidos-gui %command% ya da wrapper"]
    GUI["eidos-gui<br/>pencere, hiçbir şey bağlamaz"]
    CLI["eidos play<br/>bağlar, oyunu çalıştırır, bağlamayı kaldırır"]

    subgraph NS["Özel bağlama ad alanı, başlatma başına bir tane"]
        subgraph STACK["Data birleşimi, en üst katman önce"]
            OW["Overwrite<br/>yazılabilir katman"]
            MODS["Etkin modlar<br/>önceliğe göre, en üstteki kazanır"]
            BASE["oyunun Data klasörü<br/>en alt katman"]
        end
        VIEW["Birleşik görünüm<br/>FUSE, oyunun kendi Data yolunda"]
        GAME["Proton ve oyun"]
    end

    DISK[("Diskteki oyun klasörü<br/>asla yazılmaz")]
    OTHER["Diğer programlar<br/>dosya yöneticisi, yedekler, ikinci bir oyun"]

    STORE --> GUI
    GUI -->|Run| CLI
    CLI -->|kurar| NS
    OW ~~~ MODS ~~~ BASE
    STACK --> VIEW
    VIEW -->|sunar| GAME
    GAME -.->|yeni ve değişen dosyalar| OW
    DISK -.->|bind mount| BASE
    OTHER -->|yalnızca bunu görür| DISK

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

Bordo kutular Eidos'un parçalarıdır. Bakır kenarlı Overwrite tek yazılabilir
katmandır.

1. Mağaza `eidos-gui`'yi oyunun komutuyla başlatır: Steam oyunun başlatma seçeneği
   üzerinden, Heroic ya da Legendary ise oyunun wrapper'ı olarak ayarlanan Eidos
   üzerinden. Henüz hiçbir şey bağlanmamıştır.
2. *Run*, özel bir bağlama ad alanı kuran `eidos play`'i başlatır.
3. Bu ad alanının içinde `eidos play`, oyunun gerçek Data klasörünü en alt katman
   olarak örneğin içine bind-mount eder ve birleşik görünümü oyunun kendi Data
   yoluna bağlar: Data klasörünün üstünde öncelik sırasıyla etkin modlar, en üstte
   de tek yazılabilir katman olarak Overwrite.
4. Profilin kayıtları ve eklenti dosyaları oyunun yollarının üzerine bind-mount
   edilir. Root modları gerektirdiğinde ikinci bir birleşim oyunun kök klasörünü
   kaplar.
5. Proton ve oyun, mağazanın verdiği komutla ad alanının içinde başlar. Eidos
   oyunu hiçbir zaman kendisi Proton ile başlatmaz. Oyun çıktığında ad alanı ve
   bağlamaları onunla birlikte gider.

Tasarımı ve neden FUSE kullandığını
[internals/architecture.md](../../../docs/internals/architecture.md) açıklar.

## Ne yapar

<table>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/conflicts-pane.png" width="100%" alt="Conflicts sekmesi: çakışan yedi mod ve her birinin çekişmeli dosyalarından kaçını kazandığı, ardından seçili mod Skyrim 202X'in çekişmeli sekiz doku dosyası, her biri kazandı ya da Cathedral Landscapes veya Majestic Mountains'a kaybetti olarak işaretli, ve kazananıyla birlikte bir arşiv üyesi çakışması"><br><sub>Conflicts: her çekişmeli dosya ve onu kazanan mod</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/executables-dialog.png" width="100%" alt="DynDOLOD seçiliyken Executables iletişim kutusu: yolu, Eidos ile gelen üç DLL ve bulunamayan .NET 10 ile ön koşulları, Overwrite'ta bırakılmış Capture output into ayarı ve Pin to top, Hide from picker ve Desktop shortcut düğmeleri"><br><sub>Executables: bir aracın ön koşulları ve çıktısının gittiği yer</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/data-pane.png" width="100%" alt="Data sekmesi: ağaç olarak birleşik Data klasörü, her klasörü ve dosyayı sağlayan mod ya da Overwrite ile her satırda Reveal, View ve Hide düğmeleri"><br><sub>Data: ağaç olarak birleşik görünüm ve her dosyanın geldiği mod</sub></td>
    <td width="50%" valign="top"><img src="../../../assets/screenshots/diagnostics-pane.png" width="100%" alt="Sorun bulunmamış Diagnostics sekmesi: Freeze this version düğmesiyle oyun dosyaları, pencere boyutu, FUSE passthrough, kayıt sınırları denetlenemeyen dokuz eklenti, master'lar, Overwrite'ta kalan üretilmiş dosyalar, Rebuild prefix düğmesiyle Proton sürümü, hiçbir eklentinin yüklemediği bir arşiv ve yüklenen sekiz script extender eklentisi için kartlar"><br><sub>Diagnostics: bir çalıştırmadan önce ve sonra denetlenenler</sub></td>
  </tr>
  <tr>
    <td colspan="2" valign="top"><img src="../../../assets/screenshots/fomod-installer-top.jpg" width="100%" alt="2 adımın 1. adımında bir FOMOD kurucusu: 1K, 2K ya da 4K doku seçimi, iki isteğe bağlı ek, seçili seçeneğin önizleme görseli ve açıklaması"><br><sub>Seçeneğin görseli ve açıklamasıyla bir FOMOD kurucusu</sub></td>
  </tr>
</table>

### Modlar ve eklentiler

- Eidos basit arşivleri, FOMOD sihirbazlarını, Wrye Bash BAIN paketlerini,
  desteklenen OBMM betiklerine sahip OMOD kapsayıcılarını ve geri kalan her şeyi
  elle bir seçici üzerinden kurar. Bir FOMOD modunu yeniden kurmak ya da
  güncellemek, sihirbazı son kurulumun cevaplarıyla açar.
- Root modları (script extender ön yükleyicileri, ENB, Engine Fixes) Root Builder
  eklentisi olmadan çalışır.
- Yükleme sırasında gömülü LOOT sıralaması, oyunun hesapladığı biçimde mod
  indeksleri, eksik master uyarıları ve yönetilmeyen satırlar olarak DLC'leriniz
  ile Creation Club içeriğiniz vardır. LOOT'un kirli işaretlediği eklentiler,
  xEdit'in QuickAutoClean'i ile asla yerinde değil, `Cleaned plugins` adlı bir
  moda temizlenir.
- Ctrl+Z ve Ctrl+Shift+Z, mod listesindeki ve yükleme sırasındaki değişiklikleri
  geri alır ve yeniden yapar. Skyrim ve Fallout 4 kayıtlarında, profilin en yeni
  üç kaydından birinin kullandığı bir modu devre dışı bırakmak ya da kaldırmak
  önce sorar ve eklentileri adlandırır.

Mod listesinin sütunları, süzgeçleri ve fare hareketleri
[usage.md](docs/guide/usage.md#mod-listesi) içinde, pencerenin her sekmesi de
[Sekmeler](docs/guide/usage.md#sekmeler) altında anlatılır.

### Örnekler ve profiller

- Bir örnek ya global olup `~/.local/share/Colony/Eidos/instances/` altında
  tutulur ya da taşınabilirdir: MO2'nin taşınabilir örnekleri gibi, istediğiniz
  yere koyup taşıyabileceğiniz kendi kendine yeten bir klasör. Pencere, Steam
  başlatması ve her CLI komutu en son kullandığınız örneği kullanır ve her komut,
  oyun kimliği yerine bir örneğin klasörünü de alır
  ([usage.md](docs/guide/usage.md#örnekler-global-ve-taşınabilir)).
- Kayıtlar profile aittir. Skyrim ve Fallout 4 kayıtlarında Eidos her kaydı
  geçerli eklentilerinizle karşılaştırır ve kaydın gerektirdiğini etkinleştiren
  bir düğme gösterir. Her oturumdan sonra en yeni kayıtlar Steam Cloud için öneke
  geri kopyalanır.
- Bir örnek oyunu, oyun klasörünün bir kopyasından çalıştırabilir: bir Wabbajack
  listesinin kendi kopyası ya da *Freeze this version*'ın oluşturduğu kopya.
  Böylece bir mağaza güncellemesi oyunun çalıştırdığı dosyaları değiştirmez
  ([usage.md](docs/guide/usage.md#oyun-dosyaları-mağaza-kurulumu-veya-bir-kopya)).
- Bir profil, oyun ve araç çalıştırmaları için başlatma değişkenleri ve
  wrapper'lar taşıyabilir; *Backups* da mod listesinin, yükleme sırasının ve
  INI'lerinin geri yükleme noktalarını tutar. `eidos sessions` kaydedilmiş
  çalıştırmaları listeler ve birini geçerli durumla karşılaştırır.
- Eidos 1.18.4 ve öncesi dosyalarını `~/.config/eidos/`, `~/.local/share/eidos/`
  ve `~/.local/state/` içinde tutuyordu. Daha yeni bir sürümün ilk başlatması
  onları [Gizlilik](#gizlilik) altında listelenen Colony klasörlerine taşır
  ([internals/paths.md](../../../docs/internals/paths.md#moving-off-the-old-layout)).

### Nexus

- Tarayıcınızda Nexus'a oturum açmak, Eidos'un sitenin Mod Manager Download
  bağlantılarını almasını, güncellemeleri denetlemesini ve yazarları göstermesini
  sağlar. `install.sh`'nin sizin için çalıştırdığı `eidos nxm --register`,
  Eidos'u `nxm://` işleyicisi yapar.
- Bir güncelleme yazarın Nexus'ta belirlediği ardıl zincirini izler ve modun
  klasörünü yeni dosyayla değiştirir; eskisinin yedeği önerilir. Mod önceliğini
  ve etkin durumunu korur, kurulumda saklanan FOMOD cevapları yeniden oynatılır.
- Koleksiyonlar kendi tariflerinden, kaldığı yerden devam edebilen ilerleme ve
  Eidos'un desteklemediği adımların raporuyla kurulur. Ücretsiz bir hesapta Eidos
  eksik her gerekli dosyanın Nexus sayfasını sırayla açar ve sayfanın indirme
  düğmesine siz basarsınız
  ([usage.md](docs/guide/usage.md#bir-nexus-koleksiyonu-kurmak)).
- *Offline mode* (Preferences, Nexus) Nexus erişimini ve günlük sürüm denetimini
  durdurur.

### Araçlar

- xEdit, BodySlide, DynDOLOD ve diğer modlama araçları, birleşik görünüm üzerinden
  oyunun Wine önekinin (Steam'in Proton öneki ya da Heroic'in kurduğu) içinde
  çalışır. Yazdıkları Overwrite'a iner ve *Create mod...* bunu yeni bir moda
  taşır.
- Skyrim SE için Eidos; SSEEdit, SSEEdit QuickAutoClean, PGPatcher, Pandora,
  Nemesis, FNIS, BodySlide, DynDOLOD, TexGen, xLODGen, Synthesis ve BethINI Pie
  araçlarını oyun klasöründe, bir modun içinde ya da oyunlarınızın yanında
  tuttuğunuz araçlar klasöründe bulur; her birini gereken çalışma zamanlarıyla
  birlikte. Diğer oyunların kendi listeleri var.
- Bir aracın ön koşullarını kurana kadar hiçbir şey indirilmez. Sürüm paketi
  Microsoft'un Visual C++ 2015-2022 ve .NET 8 Desktop Runtime kurucularını ve
  .NET 10 çalışma zamanını getirir. Paket olmadan Eidos aynı dosyaları
  Microsoft'tan indirir ve her birini Eidos'a gömülü SHA-256 ile denetler.

Her aracın kurulumu, çalışma zamanları ve çıktısı
[guide/tools.md](docs/guide/tools.md) içinde.

### Tanılama

Diagnostics sekmesi eksik master'ları, hiçbir eklentinin yüklemediği arşivleri,
mod listesi kaymasını ve hasarlı bir yükleme sırasını, bir çalıştırmadan sonra da
script extender günlüğünün yüklendi olarak listelediği eklentileri gösterir. Diğer
kartlar script extender'ı oyun sürümüne göre, Steam başlatma seçeneğini, Proton
sürümünü, DLSS için `PROTON_ENABLE_NVAPI` değişkenini, `enblocal.ini` dosyasını,
`vm.max_map_count` değerini ve son oturumun çökme günlüğünü denetler; her kart
[troubleshooting.md](docs/guide/troubleshooting.md#health-kartları) içinde
listelenir.

*Find the mod behind a problem* test çalıştırmalarını her seferinde şüphelilerin
yarısıyla tekrarlar, bu yüzden 200 şüpheli yaklaşık 8 çalıştırma sürer
([usage.md](docs/guide/usage.md#bir-sorunun-arkasındaki-modu-bulmak)).
`eidos check <instance> [--json]` pencere gerektirmeyen denetimleri çalıştırır ve
bir sorun bulduğunda 1 ile çıkar. *Copy report*, ev klasörünüz `~`, kullanıcı
adınız `<user>` olarak yazılmış bir rapor kopyalar; Data sekmesindeki *Save tree*
de birleşik Data ağacını her dosyanın kaynağıyla, aynı şekilde gizlenmiş olarak
yazar.

## Desteklenen oyunlar

| Oyun | Durum | Notlar |
|---|---|---|
| Skyrim Special Edition ve Anniversary Edition | her gün oynanıyor | SKSE, ön yükleyiciler, Creation Club, LOOT |
| Fallout 4 | baştan sona bağlandı, test edenlere ihtiyaç var | F4SE otomatik devreye alınır, arşiv geçersizleştirme, yıldızlı yükleme sırası, LOOT, `.fos` kayıtları ([guide/fallout4.md](docs/guide/fallout4.md)) |
| Skyrim LE, Skyrim VR, Enderal SE, Fallout 4 VR, Starfield | bağlandı, test edenlere ihtiyaç var | |
| Fallout 3, Fallout NV, Oblivion, Morrowind | bağlandı, test edenlere ihtiyaç var | oyun eklentileri dosya tarihine göre sıralar; Eidos tarihleri yalnızca bağlamanın içinde ayarlar, profil başına bir sıra |
| Stellar Blade | bağlandı, test edenlere ihtiyaç var | `~mods` içinde Unreal `.pak` modları |
| Stardew Valley | bağlandı, test edenlere ihtiyaç var | SMAPI modları, SMAPI ayrıca kurulur; yalnızca Proton altındaki Windows sürümü |
| 7 Days to Die | bağlandı, test edenlere ihtiyaç var | oyunun yanındaki `Mods/` klasörleri |
| Crimson Desert | bağlandı, test edenlere ihtiyaç var | yalnızca kod modları (`bin64` içinde ASI, ReShade, yükleyici DLL'leri); PAZ veri modları desteklenmez |

Bir oyun tek bir TOML dosyasıdır ve sizinki yeniden derlemeden
`~/.config/Colony/Eidos/games/` içine konabilir
([internals/adding-games.md](../../../docs/internals/adding-games.md)).

## Kurulum

Gerekenler:

- x86_64 Linux. Sürüm ikili dosyaları glibc 2.39 ya da daha yenisini gerektirir.
- FUSE 3: `PATH`'inizde `fusermount3` ve kullanıcınızın açabildiği bir
  `/dev/fuse`.
- Mod arşivleri için bir 7-Zip ikilisi (`7z`, `7zz` ya da `7za`).
- Wine öneki oluşsun diye mağazasının en az bir kez başlattığı bir Proton oyunu.
  Eidos, [Desteklenen oyunlar](#desteklenen-oyunlar) altındaki her oyunun Steam
  kopyasını algılar. Heroic ya da Legendary üzerinden çalışan Skyrim SE'nin GOG ve
  Epic kopyalarını, Fallout 3 ile Fallout: New Vegas'ın Epic kopyalarını ve
  Stardew Valley'nin GOG kopyasını da algılar.
- Ayrıcalıksız kullanıcı ad alanları. Bir çekirdek ayarı bunları engellediğinde
  (`kernel.unprivileged_userns_clone=0`, `user.max_user_namespaces=0` ya da
  AppArmor'un `kernel.apparmor_restrict_unprivileged_userns=1` ayarı), başlatma
  hatası ayarın adını verir ve onu değiştiren `sudo sysctl` komutunu gösterir.

Ardından:

1. Eidos'u Colony'den kurun ya da
   [son sürümden](https://github.com/Project-Colony/Eidos/releases/latest)
   `eidos-linux-bundle.tar.gz` dosyasını indirin, açın ve `./install.sh`
   çalıştırın (bkz. [Doğrudan ikili indirme](#doğrudan-ikili-indirme)).
2. Steam'de oyuna sağ tıklayın, Properties'i açın ve Launch Options'ı aşağıdaki
   tablodaki gibi, Eidos'un mutlak yolu ve ardından `%command%` olarak ayarlayın.
3. Play'e basın. Eidos o oyunun örneğinde açılır. Modları kurun, LOOT ile
   sıralayın, ardından oyunu birleşik görünüm üzerinden başlatmak için *Run*'a
   basın.

| Kurulum | Başlatma seçeneği ya da wrapper | Kılavuz |
|---|---|---|
| Colony | `~/.local/share/Colony/apps/Eidos/eidos-linux %command%` | [Colony üzerinden](docs/guide/install.md#colony-üzerinden) |
| Sürüm paketi | `~/.local/bin/eidos-gui %command%`, ya da `./install.sh --system` sonrasında `/usr/local/bin/eidos-gui %command%` | [Bir sürüm paketi](docs/guide/install.md#bir-sürüm-paketi) |
| Arch paketi | `/usr/bin/eidos-gui %command%` | [Arch](docs/guide/install.md#arch) |
| `just install` ile kaynaktan derleme | `~/.local/bin/eidos-gui %command%` | [Kaynaktan](docs/guide/install.md#kaynaktan) |
| Heroic, yukarıdaki GOG ve Epic kopyaları için | Heroic'te oyunun ayarlarında, yürütülebilir dosya olarak `eidos-gui`'nin (ya da `eidos-linux`'un) mutlak yolunu taşıyan, argümansız bir wrapper | [Oyunu başlatmak](docs/guide/usage.md#oyunu-başlatmak) |
| Tek başına Legendary | `~/.config/legendary/config.ini` dosyasında oyunun `[<app>]` bölümü altında ya da `[default]` altında `wrapper =` ve `eidos-gui`'nin (ya da `eidos-linux`'un) mutlak yolu | [Oyunu başlatmak](docs/guide/usage.md#oyunu-başlatmak) |

### Colony üzerinden (önerilen)

[Colony](https://github.com/Project-Colony/Colony) içinde Eidos'u arayın ve kurun.
Güncellemeler başlatıcı üzerinden gelir. Colony tek bir dosya kurar, `eidos-linux`:
pencere, ayrıca `eidos` adlı bir bağlantı üzerinden çağrıldığında `eidos` komut
satırı. Bu dosya ne NIF model önizleme yardımcısını ne de sürüm paketinin Microsoft
çalışma zamanlarını taşır. Yardımcı olmadan önizleme bölmesi bir uyarı gösterir ve
geri kalan her şey çalışır; bir aracın ön koşullarını kurduğunuzda ise Eidos bir
çalışma zamanını Microsoft'tan indirir. `eidos` bağlantısını ve Nexus indirme
işleyicisini [install.md](docs/guide/install.md#colony-üzerinden) açıklar.

### Arch Linux

Eidos AUR'da yoktur. Bu deponun bir klonundan PKGBUILD, güncel `main` dalını
`eidos-git` paketi olarak derler:

```bash
cd packaging && makepkg -si
```

Paket `eidos`, `eidos-gui`, `eidos-nif-preview`, `eidos-fuse` ve `eidos-launch`
dosyalarını sistem genelinde bir `nxm://` işleyicisi, bir masaüstü girdisi ve
simgelerle birlikte `/usr/bin` içine kurar ve `fuse3`, `7zip` ile `xdg-utils`
paketlerine bağımlıdır. `runtimes/` klasörü getirmez, bu yüzden Microsoft çalışma
zamanları bir araç ihtiyaç duyduğunda indirilir. Güncellemek için `makepkg -si`
komutunu yeniden çalıştırın.

### Doğrudan ikili indirme

[Son sürümden](https://github.com/Project-Colony/Eidos/releases/latest) bir dosya
indirin:

| Dosya | Nedir |
|---|---|
| `eidos-linux` | Colony'nin kurduğu biçimde, tek dosyada programın tamamı |
| `eidos-linux-bundle.tar.gz` | `eidos`, `eidos-gui`, NIF önizleme yardımcısı, Visual C++ 2015-2022 ve .NET 8 Desktop Runtime kurucuları ile .NET 10 çalışma zamanı, simgeler, lisans bildirimleri ve masaüstü girdisini ve Nexus indirme işleyicisini kaydeden bir kurucu |

Önce indirdiğinizi [Kod imzalama politikası](#kod-imzalama-politikası) bölümünün
gösterdiği gibi denetleyin, ardından:

```bash
tar xzf eidos-linux-bundle.tar.gz
cd eidos-linux-bundle
./install.sh
```

Kurucu ikili dosyaları sudo olmadan `~/.local/bin` içine koyar ve paketin
`runtimes/` klasörünü `~/.local/share/Colony/Eidos/runtimes` içine kopyalar.
Seçenekleri (`--system`, `--bindir DIR`, `--from DIR` ve deneysel FUSE passthrough
için `--cap`) [install.md](docs/guide/install.md#bir-sürüm-paketi) içinde.

Eidos kendini güncellemez. Güncellemek için yeni paketin `install.sh` dosyasını
çalıştırın (diğer yollar [Güncelleme](docs/guide/install.md#güncelleme) içinde).
Daha yeni bir sürüm çıktığında menü çubuğunda Help'ten sonra sürüm notlarına bir
bağlantı belirir; Eidos'un ne zaman denetlediğini [Gizlilik](#gizlilik) altındaki
Sürüm denetimi satırı söyler.

### Kaynaktan derleme

```bash
git clone https://github.com/Project-Colony/Eidos && cd Eidos
just build
just install
```

Rust 1.100 ya da daha yenisi, ayrıca NIF önizleme yardımcısı için `just`, CMake
3.20+ ve bir C++17 derleyicisi gerekir. `just build` tek bir codegen unit ve fat
LTO ile release profilini kullanır; `just profile=dev build` daha hızlı derler.
Derleme süreleri, ikili dosya boyutları ve `just` olmadan kullanılacak komutlar
[install.md](docs/guide/install.md#kaynaktan) içinde.

### Steam başlatma seçenekleri

Eidos oyunun başlatma komutu olarak çalışır; oyun başlamadan önce bağlamayı böyle
yapar. Çoğu kurulum yalnızca şu satıra ihtiyaç duyar:

```
~/.local/bin/eidos-gui %command%
```

> [!IMPORTANT]
> Steam `PATH`'inizi okumaz. Kurulumunuzun mutlak yolunu, [Kurulum](#kurulum)
> altındaki tablonun listelediği gibi yazın. Colony'den bu yol
> `~/.local/share/Colony/apps/Eidos/eidos-linux` olur.

Play'e basmak yerine Eidos'u kendiniz açarsanız *Run* oyunu mağazasına devreder:
`steam -applaunch <appid>` çalıştırır, bir `heroic://launch` bağlantısı açar ya da
`legendary launch <app>` çalıştırır. Mağaza ardından başlatma seçeneğini ya da
wrapper'ı uygular ve Eidos'u yeniden başlatır; o pencerede *Run*'a basarsınız.
Mağazadaki ayar eksikse *Run* hiçbir şey başlatmaz ve hangi ayarın ekleneceğini
gösterir. *Start the game at once when a store opens Eidos* (Preferences,
öntanımlı olarak kapalı) açıkken, hiçbir şey ilgi gerektirmiyorsa Eidos
Diagnostics denetimlerini çalıştırır ve oyunu penceresini göstermeden başlatır.

Ortam değişkenleri bu satırın önüne gelir. Onları birleştirebilirsiniz.

| Şunu isterseniz | Satırın önüne koyun |
|---|---|
| Community Shaders ile DLSS | `PROTON_ENABLE_NVAPI=1`. Onsuz DLSS başlamaz ve hiçbir hata görünmez; tam denetim listesi [guide/graphics.md](docs/guide/graphics.md) içinde |
| ekranda bir FPS sayacı | `DXVK_HUD=fps` |
| modsuz, sürücü düzeyinde kare aradeğerleme (RTX 40/50) | `NVPRESENT_ENABLE_SMOOTH_MOTION=1`, asla Community Shaders'ın kendi kare üretimiyle birlikte değil |
| bir hata bildirimi için ayrıntılı günlükler | `EIDOS_LOG=debug` (oturum günlükleri `~/.local/share/Colony/Eidos/logs/` içine iner) |
| bu başlatmanın tek bir taşınabilir örneğe sabitlenmesi | `EIDOS_INSTANCE=/path/to/folder`. Onsuz Eidos en son kullandığınız örneği açar |
| *Start the game at once* açıkken tek bir başlatma için pencere | `EIDOS_WINDOW=1` |

DLSS ve kare üretimiyle Community Shaders için satır şöyle olur:

```
PROTON_ENABLE_NVAPI=1 ~/.local/bin/eidos-gui %command%
```

Aynı değişkenler bunun yerine bir profilin başlatma değişkenlerine de yazılabilir;
bu onları profil başına tutar ve araç çalıştırmalarına da uygular
([usage.md](docs/guide/usage.md#profil-başına-değişkenler-ve-wrapperlar)).
Bağlamanın hata ayıklama anahtarları (`EIDOS_FUSE_STATS`, `EIDOS_FUSE_THREADS`,
`EIDOS_FUSE_TRACE` ve önbellek ile indeks ikiye bölme düğmeleri)
[troubleshooting.md](docs/guide/troubleshooting.md#vfsi-tanılamak) içinde;
`EIDOS_FUSE_PASSTHROUGH` ise
[Passthrough neden öntanımlı olarak kapalı](docs/guide/troubleshooting.md#passthrough-neden-öntanımlı-olarak-kapalı)
bölümünde anlatılır.

## Belgeler

Her şey [docs/](docs/) içindedir ve kimin okuduğuna göre
[docs/README.md](docs/README.md) sayfasında dizinlenmiştir. Çoğu kişinin ihtiyaç
duyduğu sayfalar:

| Belge | Neyi kapsar |
|---|---|
| [guide/install.md](docs/guide/install.md) | Eidos'u makinenize kurmak ve Steam'i ona yönlendirmek |
| [guide/usage.md](docs/guide/usage.md) | baştan sona CLI ve GUI |
| [guide/tools.md](docs/guide/tools.md) | xEdit, BodySlide, DynDOLOD: onları eklemek ve adlarının seçtiği çalışma zamanları |
| [guide/fallout4.md](docs/guide/fallout4.md) | Fallout 4: neden bir başlatma hilesine ihtiyaç duymadığı, sürüm dalları, NVIDIA silah enkazı çökmesi |
| [guide/graphics.md](docs/guide/graphics.md) | Community Shaders, DLSS ve kare üretimi: başlatma seçeneği ve onları hata vermeden durduran ayarlar |
| [guide/troubleshooting.md](docs/guide/troubleshooting.md) | bir şey ters göründüğünde: anahtarlar, sayaçlar, bilinen sorunlar |

Güvenlik politikası ve bir güvenlik açığının nasıl bildirileceği
[SECURITY.md](../../../SECURITY.md) içinde.

## Çeviriler

Bir oyuncunun ihtiyaç duyduğu sayfalar 15 dile çevrilmiştir. İngilizce asıldır:
bir çeviri onunla uyuşmadığında doğru olan İngilizce dosyadır.

[Français](../fr/README.md) | [Русский](../ru/README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | [Português (BR)](../pt-BR/README.md) | [简体中文](../zh-CN/README.md) | [Polski](../pl/README.md) | [Italiano](../it/README.md) | [Українська](../uk/README.md) | [日本語](../ja/README.md) | [繁體中文](../zh-TW/README.md) | [Čeština](../cs/README.md) | [한국어](../ko/README.md) | [Türkçe](README.md) | [Nederlands](../nl/README.md)

Geri kalan her şey İngilizcedir: `docs/internals/`, `docs/project/`,
`CHANGELOG.md` ve `SECURITY.md`. Her çeviri, yapıldığı İngilizce dosyanın hash'ini
taşır ve güncelliğini yitirmiş bir çeviri güncellenip yeniden damgalanana kadar CI
başarısız olur
([internals/contributing.md](../../../docs/internals/contributing.md#build-and-test)).

## Kod imzalama politikası

Her sürüm dosyası, hiçbir zaman bir geliştirici makinesinde değil, CI içinde
Project Colony kuruluşu tarafından imzalanır. Sürüm sayfasında her dosyanın
yanında:

| Dosya | Nedir |
|---|---|
| `<asset>.sig` | kuruluşun sürüm anahtarıyla yapılmış, dosya üzerinde bir ed25519 imzası |
| `<asset>.meta` | dosyayı adına, sha256 değerine ve sürüm numarasına bağlayan üç satır |
| `<asset>.meta.sig` | `.meta` üzerinde bir ed25519 imzası |

Özel anahtar bir kuruluş sırrıdır ve yalnızca hiçbir şey derlemeyen bir işte,
paylaşılan
[sign-and-publish iş akışı](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/.github/workflows/sign-and-publish.yml)
tarafından kullanılır; Eidos'u derleyen işler onu asla görmez. Colony, Eidos'u
kurmadan ya da güncellemeden önce üç dosyanın hepsini denetler ve kurulu
olandan daha eski bir sürümü reddeder. İndirdiğiniz bir dosyayı OpenSSL 3 ile
kendiniz denetlemek için (aynı komutlar her dosya için çalışır):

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

Sürümlerin nasıl derlendiği, imzalandığı ve yayımlandığı:
[design/releases.md](https://github.com/Project-Colony/Project-Colony-Resources/blob/main/design/releases.md#5-signing).

## Gizlilik

Eidos telemetri, analiz verisi ya da çökme raporu göndermez. Yalnızca bu tablodaki
sunuculara bağlanır ve onlara da yalnızca orada belirtilen eylem için. Offline kipi
(Preferences, Nexus) Nexus'a giden her bağlantıyı ve günlük sürüm denetimini
durdurur.

| Veri | Saklanır ya da gönderilir | Nereye ve neden |
|---|---|---|
| Tercihler, örnek listesi, oyun tanımları ve eklenti manifest dosyaları | saklanır | `~/.config/Colony/Eidos/` |
| Örnekler, araç çalışma zamanları, oturum günlükleri | saklanır | `~/.local/share/Colony/Eidos/` ya da taşınabilir bir örnek için seçtiğiniz klasör |
| LOOT ana listeleri | saklanır | `~/.cache/Colony/Eidos/loot/` |
| Sürüm denetimi | gönderilir | Başlangıçta, günde en fazla bir kez, `api.github.com/repos/Project-Colony/Eidos/releases/latest` adresine bir istek. Eidos yalnızca sürüm etiketini okur ve hiçbir şey indirmez. Öntanımlı olarak açıktır ve Preferences'ta kapatılır; Offline kipinde ve `/usr/local` dışında `/usr` altına kurulmuş, paket yöneticisinin güncellediği bir kopyada atlanır. [GitHub gizlilik bildirimi](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Nexus oturum açma | gönderilir | Oturum açmak tarayıcınızda `users.nexusmods.com` adresini açar; site sonucu, Eidos'un yalnızca o oturum açma için `127.0.0.1` üzerinde açtığı bir dinleyiciye geri verir. Eidos ardından bunu `users.nexusmods.com/oauth/token` adresinde jetonlarla takas eder ve Nexus'un onları imzaladığı açık anahtarları getirir. [Nexus Mods gizlilik politikası](https://help.nexusmods.com/article/20-privacy-policy) |
| Nexus kimlik bilgileri | saklanır | Erişim ve yenileme jetonları, 0600 kipinde `~/.config/Colony/Eidos/nexus.ini` içinde. Daha eski bir Eidos'un oraya yazdığı bir `api_key=` satırı korunur ama asla okunmaz. Onu silebilirsiniz. |
| Nexus istekleri | gönderilir | Bir Nexus özelliğini kullandığınızda `api.nexusmods.com`: hesap adınız ve premium durumunuz, mod ve dosya ayrıntıları, güncelleme denetimleri, koleksiyonlar ve indirme bağlantıları. Onaylarınız ve takip ettiğiniz modlar her güncelleme denetiminde okunur ve Endorse ya da Track'e bastığınızda yazılır. Mod gereksinimleri, açıklamalar ve değişiklik günlükleri ile koleksiyon araması `api.nexusmods.com/v2/graphql` adresine gider. Her istek erişim jetonunuzu taşır ve Eidos'u ve sürümünü belirtir. |
| Nexus indirmeleri | gönderilir | İstediğiniz dosyalar, indirme bağlantısının belirttiği Nexus CDN sunucusundan; örneğin indirmeler klasörüne, her birinin yanında MO2 biçiminde bir `.meta` ile kaydedilir. |
| `nxm://` bağlantıları | saklanır | `install.sh`'nin sizin için çalıştırdığı `eidos nxm --register`, `~/.local/share/applications/eidos-nxm.desktop` dosyasını yazar ve onu `xdg-mime` üzerinden `nxm://` işleyicisi yapar; böylece sitenin Mod Manager Download düğmesi bağlantısını Eidos'a verir. Arch paketi aynı girdiyi sistem genelinde kurar. |
| LOOT ana listeleri | gönderilir | Bir oyunun ilk LOOT sıralamasında ve her güncelleme istediğinizde `raw.githubusercontent.com/loot/...`. Size ait hiçbir şey gönderilmez. [GitHub gizlilik bildirimi](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) |
| Araç çalışma zamanları | gönderilir | Yalnızca bir aracın ön koşullarını kurduğunuzda ve yalnızca sürüm paketinin getirmediği şeyler için (tek dosya `eidos-linux` ve kaynaktan derleme hiçbir şey getirmez): `builds.dotnet.microsoft.com` adresinden .NET 10 çalışma zamanı ve `download.visualstudio.microsoft.com` adresinden Visual C++ ve .NET 8 kurucuları, her biri Eidos'a gömülü SHA-256 ile eşleşmedikçe reddedilir; her zaman `builds.dotnet.microsoft.com` adresinden .NET 10 SDK, aynı şekilde denetlenerek; ve diğer ön koşullar (.NET Framework 4.8, XACT, .NET 6 ve 7) için, kurduğunu Microsoft'tan ve winetricks'in kullandığı diğer sunuculardan indiren `winetricks`. [Microsoft gizlilik bildirimi](https://www.microsoft.com/en-us/privacy/privacystatement) |
| Oturum günlükleri | saklanır | `~/.local/share/Colony/Eidos/logs/`, 0600 kipinde: örnek başına on oturum, 30 gün sonra temizlenir. Ev klasörünüz `~`, kullanıcı adınız `<user>` olarak yazılır, böylece bir günlük bir hata kaydına olduğu gibi yapıştırılabilir. Siz göndermedikçe makinenizden asla çıkmazlar. |
| Çalıştırma kayıtları | saklanır | `<instance>/logs/sessions/`: her oyun ya da araç çalıştırması için profil, sürümleri ve Nexus dosya kimlikleriyle etkin modlar, eklenti sırası, her profil INI dosyasının sağlama toplamı, oyun ve Eidos sürümleri, çıkış kodu ve çalıştırmanın oluşturduğu kayıtlar. En yeni 50 tanesi tutulur, `eidos sessions` onları okur ve `eidos pack` onları dışarıda bırakır. Makinenizde kalırlar. |
| Güncelleme raporları | saklanır | `<instance>/logs/updates/<mod>.json`: son güncellemenin ya da Replace'in o modun klasöründe neyi değiştirdiği. `eidos pack` onları dışarıda bırakır. |
| Kısayollar | saklanır | `install.sh`, `eidos.desktop` dosyasını ve simgelerini `~/.local/share` altına yazar; oluşturduğunuz bir araç ya da profil kısayolu `~/.local/share/applications` içine gider. |
| Masaüstü bildirimleri | hiçbiri | Öntanımlı olarak kapalıdır. Açıkken, D-Bus üzerinden (`org.freedesktop.Notifications`) masaüstünüzün bildirim hizmetine gider ve biten işi adlandırır. |
| Açtığınız bağlantılar | hiçbiri | Mod sayfaları ve diğer bağlantılar `xdg-open` üzerinden kendi tarayıcınızda açılır. |
| Eklentiler | hiçbiri | Kurduğunuz [eklentiler](docs/guide/extensions.md) makinenizde kendi programları olarak çalışır. Ne yaptıkları bu tablonun kapsamında değildir. |

## Lisans

Eidos'un özgün kodu GPL-3.0-or-later lisanslıdır; bkz. [LICENSE](../../../LICENSE).
Şu bölümler "or later" seçeneği olmadan GPL-3.0 lisanslıdır:

- `eidos-install` içindeki OMOD betik çevirileri; bkz.
  [özgün geliştiricilere verilen atıflar](../../../crates/eidos-install/src/install/omod/known_handlers/UPSTREAM.md);
- gömülü nifly kitaplığı üzerine kurulu `eidos-nif-preview` yardımcısı; bkz.
  [bileşen lisansları ve geliştirici atıfları](../../../crates/eidos-nif-preview/UPSTREAM.md);
- yükleme sırası kodunun bağladığı ve `GPL-3.0` beyan eden `esplugin` ve
  `libloadorder` crate'leri.

İkili dosyalardaki diğer Rust crate'leri kendi lisanslarını korur (MIT,
Apache-2.0, BSD ve benzerleri). Sürüm paketi, her crate'in ve lisansının bir
dizinini içeren `licenses/crates/` klasöründe onların bildirimlerini taşır.

İkili dosyalar ayrıca Microsoft'un kendi DirectX yeniden dağıtılabilir
DLL'lerinden sekizini gömer (`d3dcompiler_47`, `d3dcompiler_43`, `d3dx9_43` ve
`d3dx11_43`, 32 ve 64 bit); bunlar gzip ile sıkıştırılmış olarak saklanır (17,9 MB
yerine 7,9 MB). Eidos bunları bir mod ya da araç ihtiyaç duyduğunda oyunun
önekine açar. Microsoft'un yeniden dağıtım koşullarına tabi kalırlar; bkz.
[kaynak bilgileri](../../../crates/eidos-gamefeatures/assets/PROVENANCE.md).

Sürüm paketi ayrıca `runtimes/` altında, Microsoft'un yayımladığı biçimde,
Microsoft'un Visual C++ 2015-2022 kurucularını, .NET 8 Desktop Runtime kurucusunu
ve .NET 10 çalışma zamanı zip dosyasını taşır. Koşulları
`licenses/microsoft-runtimes/` içindedir (`vc_redist.txt`, `dotnet.txt`).

### Teşekkürler

- [ModOrganizer2](https://github.com/ModOrganizer2/modorganizer) ve
  [usvfs](https://github.com/ModOrganizer2/usvfs): Eidos onların davranışını
  izler ve MO2 uyumluluğu onların kaynak koduna karşı denetlendi
- [LOOT](https://loot.github.io/): libloot üzerinden sıralama motoru
- [Fluorine-Manager](https://github.com/SulfurNitride/Fluorine-Manager),
  [Limo](https://github.com/limo-app/limo) ve diğer Linux yöneticileri:
  [project/landscape.md](../../../docs/project/landscape.md) Eidos'u her biriyle
  karşılaştırır
