<a id="readme-top"></a>

[![Contributors][contributors-shield]][contributors-url]
[![Forks][forks-shield]][forks-url]
[![Stargazers][stars-shield]][stars-url]
[![Issues][issues-shield]][issues-url]
[![License][license-shield]][license-url]

<br />
<div align="center">
  <a href="https://github.com/akiciemir/spaces">
    <img src="assets/logo.svg" alt="Logo" width="80" height="80">
  </a>

  <h3 align="center">Spaces</h3>

  <p align="center">
    Windows 11 için Hyprland tarzı çalışma alanları: <code>Win+1…9</code> sanal masaüstleri arasında geçer; her birinin kendi duvar kâğıdı, masaüstü klasörü, Desklet düzeni ve uygulamaları olur.
    <br />
    <a href="#kullanım"><strong>Belgeleri incele »</strong></a>
    <br />
    <br />
    <a href="https://github.com/akiciemir/spaces/releases">İndir</a>
    &middot;
    <a href="https://github.com/akiciemir/spaces/issues/new?labels=bug">Hata bildir</a>
    &middot;
    <a href="https://github.com/akiciemir/spaces/issues/new?labels=enhancement">Özellik iste</a>
    <br />
    <a href="README.md">English</a> | Türkçe
  </p>
</div>

<details>
  <summary>İçindekiler</summary>
  <ol>
    <li><a href="#proje-hakkında">Proje hakkında</a><ul><li><a href="#kullanılanlar">Kullanılanlar</a></li></ul></li>
    <li><a href="#başlarken">Başlarken</a><ul><li><a href="#gereksinimler">Gereksinimler</a></li><li><a href="#kurulum">Kurulum</a></li></ul></li>
    <li><a href="#kullanım">Kullanım</a><ul><li><a href="#ayarlar">Ayarlar</a></li><li><a href="#bilinen-sınırlar">Bilinen sınırlar</a></li></ul></li>
    <li><a href="#yol-haritası">Yol haritası</a></li>
    <li><a href="#katkı">Katkı</a></li>
    <li><a href="#lisans">Lisans</a></li>
    <li><a href="#iletişim">İletişim</a></li>
    <li><a href="#teşekkürler">Teşekkürler</a></li>
  </ol>
</details>

<a id="proje-hakkında"></a>

## Proje hakkında

Windows'ta sanal masaüstleri zaten var, ama Win+Tab ile geçmek yavaş ve her masaüstü aynı görünüyor. Spaces onları çalışma alanına çevirir:

- `Win+1…9` 1'den 9'a kadar alana geçer. `Win+Shift+1…9` etkin pencereyi oraya gönderir ve onunla birlikte gider.
- Her alanın kendi duvar kâğıdı, kendi Masaüstü klasörü (masaüstündeki dosyalar o alana ait olur), kendi [Desklet](https://github.com/akiciemir/desklet) düzeni ve alana ilk girişte açılan bir uygulama grubu olabilir.
- Nasıl geçtiğin fark etmez: Spaces kısayolları, Win+Tab, `Win+Ctrl+Sol/Sağ` ya da Görev Görünümü, hepsinde alan uygulanır.
- Her geçişte küçük bir gösterge alan numarasını ve adını gösterir.
- Her şey Spaces çalışırken yeniden yüklenen tek bir `config.json` dosyasında.

Spaces masaüstü silmez, dosyalarını taşımaz ya da silmez ve kapanırken Masaüstü klasörünü eski haline getirir.

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="kullanılanlar"></a>

### Kullanılanlar

* [![Rust][Rust-badge]][Rust-url]
* Sanal masaüstü API'si için [winvd](https://github.com/Ciantic/VirtualDesktopAccessor)

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="başlarken"></a>

## Başlarken

<a id="gereksinimler"></a>

### Gereksinimler

- Windows 11 24H2 (build 26100) ya da daha yenisi, x64. Windows 10 ve eski Windows 11 sürümleri desteklenmez.
- Rust stable, yalnızca kaynaktan derlemek için.

Spaces sanal masaüstlerini belgelenmemiş bir Windows arayüzüyle yönetir. Bir Windows güncellemesi bunu bozabilir. O durumda Spaces `Win+1…9`'u bırakır, Masaüstü klasörünü geri yükler ve yeni sürüm çıkana kadar "Desteklenmeyen Windows sürümü" der.

<a id="kurulum"></a>

### Kurulum

Son sürümü indirir, oturum açılışında başlamasını ayarlar ve Spaces'ı başlatır:

```powershell
irm https://raw.githubusercontent.com/akiciemir/spaces/main/install.ps1 | iex
```

Ya da bir klondan, derlediğin veya indirdiğin bir exe ile:

```powershell
.\install.ps1 -FromSource                 # cargo ile derler
.\install.ps1 -Exe C:\Downloads\spaces.exe
```

Kurulum `spaces.exe`'yi `%LOCALAPPDATA%\spaces`'e koyar, Başlat menüsüne kısayol ekler, oturum açılışında başlamasını ayarlar ve hemen başlatır. Kaldırmak için:

```powershell
.\uninstall.ps1
```

Kaldırma betiği Spaces'ı kapatır, Masaüstü klasörünü Spaces'tan önceki haline getirir; exe'yi, kısayolu ve oturum açılışı kaydını siler. `%USERPROFILE%\Spaces` (alanların masaüstü dosyaları) ve `%USERPROFILE%\.config\aea\.spaces` (config, durum ve log) klasörlerine dokunmaz; istersen silmen için ikisinin de yolunu yazar.

Exe imzalı değil, bu yüzden SmartScreen ilk çalıştırmada uyarabilir.

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="kullanım"></a>

## Kullanım

| Kısayol | İş |
|---|---|
| `Win+1` … `Win+9` | O alana geç |
| `Win+Shift+1` … `Win+Shift+9` | Etkin pencereyi o alana taşı (ve onunla git) |
| `Win+Alt+S` | Spaces kısayollarını duraklat ya da devam ettir |

N. alan, N. sanal masaüstüdür. Spaces açılışta eksik masaüstlerini sona ekler ve hâlâ Windows'un varsayılan adını ("Masaüstü 2") taşıyanlara alanın adını verir. Senin verdiğin ad korunur. Alandan fazla masaüstün varsa fazlalar eskisi gibi çalışır, Spaces onlara dokunmaz; karşılığında alan olmayan `Win+N` her zamanki gibi Windows'a gider.

`Win+1…9` normalde görev çubuğundaki N. uygulamayı açar. Spaces çalışırken bu tuşlar alan değiştirir. Bir tuşta Windows davranışını korumak için `keys` içinde onu `"none"` yap ya da Spaces'ı tepsiden veya `Win+Alt+S` ile duraklat.

Tepsi menüsünde alanlar (tıklayınca geçer), Duraklat, Config'i aç, Log'u aç, Yeniden yükle ve Çıkış var. `spaces.exe --quit` çalışan Spaces'ı komut satırından kapatır; Spaces çalışırken `spaces.exe`'yi yeniden başlatmak config'i yeniden yükler.

<a id="ayarlar"></a>

### Ayarlar

Config dosyası `%USERPROFILE%\.config\aea\.spaces\config.json`. İlk açılışta varsayılanlarla oluşturulur ve kaydettiğinde yeniden yüklenir. Hata varsa Spaces son geçerli config'le devam eder ve hatayı gösterir.

```json
{
  "language": "auto",
  "spaces": [
    { "name": "Genel", "desktop": "default" },
    {
      "name": "Kod",
      "wallpaper": "C:\\Users\\ben\\Pictures\\kod.jpg",
      "desktop": "auto",
      "desklet": "kod",
      "apps": [
        { "run": "code", "match": "Code.exe" },
        { "run": "wt", "args": "-d C:\\src", "match": "WindowsTerminal.exe" }
      ]
    }
  ],
  "launch": "first",
  "follow": true,
  "osd": { "enabled": true, "duration_ms": 600, "anim_ms": 200 },
  "keys": { "win+1": "space 1", "win+shift+1": "move 1" }
}
```

| Anahtar | Varsayılan | Anlamı |
|---|---|---|
| `language` | `"auto"` | `"auto"` (Windows görüntü dili), `"en"` ya da `"tr"` |
| `spaces` | 3 alan | Masaüstü sırasıyla 1 ile 9 arası alan |
| `spaces[].name` | `"1"`, `"2"`, `"3"` | Göstergede, tepside ve masaüstü adı olarak görünür. Benzersiz olmalı |
| `spaces[].wallpaper` | `null` | Bir resmin tam yolu. Boşsa bu alanda duvar kâğıdı değişmez |
| `spaces[].desktop` | ilki `"default"`, diğerleri `"auto"` | Masaüstü klasörü: `"default"` senin kendi Masaüstün, `"auto"` `%USERPROFILE%\Spaces\<ad>\Desktop` (gerektiğinde oluşturulur) ya da tam bir yol |
| `spaces[].desklet` | `null` | Desklet düzen adı (`A-Z a-z 0-9 _ -`, en çok 64). Boşsa Desklet'e bir şey söylenmez |
| `spaces[].apps` | `[]` | Alana girince, o alanda penceresi yoksa başlatılacak uygulamalar |
| `spaces[].apps[].run` | | Ne başlatılacak, Win+R'deki gibi: exe adı, yol ya da kısayol |
| `spaces[].apps[].args` | `null` | Komut satırı argümanları |
| `spaces[].apps[].cwd` | `null` | Çalışma klasörü |
| `spaces[].apps[].match` | | Penceresinin exe dosya adı, örneğin `Code.exe` (büyük/küçük harf fark etmez). O masaüstünde zaten çalışıp çalışmadığına bakmak için |
| `launch` | `"first"` | `"first"`: uygulamaları yalnızca Spaces açıldıktan sonraki ilk girişte başlat; `"always"`: her girişte |
| `follow` | `true` | `Win+Shift+N`'den sonra pencereyle birlikte git |
| `osd` | | Geçiş göstergesi |
| `osd.enabled` | `true` | Göster |
| `osd.duration_ms` | `600` | Geçişler dahil ne kadar kalacağı (1 ile 10000 arası) |
| `osd.anim_ms` | `200` | Belirme ve kaybolma süresi (her biri); iki katı `osd.duration_ms` içine sığmalı |
| `osd.font` | `"Segoe UI Variable"` | Yazı tipi adı |
| `osd.size` | `28` | %100 ölçekte punto cinsinden yazı boyutu (6 ile 200 arası) |
| `osd.background` | `"#1f1f1fe6"` | Kutu rengi, `#RRGGBB` ya da `#RRGGBBAA` (alfa bütün kutuyu saydamlaştırır) |
| `osd.foreground` | `"#ffffff"` | Yazı rengi |
| `osd.corner` | `12` | Köşe yarıçapı (0 ile 100 arası) |
| `keys` | aşağıda | Kısayoldan işe eşleme |

`keys` bir kısayolu (`win`, `ctrl`, `alt`, `shift` ve bir tuş: harf, rakam, `f1`…`f24`, `left`, `right`, `up`, `down`, `space`, `enter`, `escape`, `tab`, `backspace`) bir işe eşler: `space N`, `move N`, `pause`, `reload` ya da `none`. Varsayılanlar: `win+1…9` → `space N`, `win+shift+1…9` → `move N`, `win+alt+s` → `pause`. Spaces, Windows'a ya da diğer aea araçlarına ait kısayolları (`Win+F`, `Win+Shift+C`, `Win+Shift+D`, `Ctrl+Shift+V`, `Win+Alt+V`, `Win+Alt+D`, `Win+Ctrl+Sol/Sağ` ve Tile'ın `Win+Alt+…` kısayolları) kabul etmez ve nedenini log'a yazar.

Spaces, config'in yanında `state.json` ve `spaces.log` (1 MB'ta döner) tutar.

#### Masaüstü klasörleri

Geçişte Spaces, Windows'un Masaüstü klasörünü alanın klasörüne çevirir. Hiçbir şey taşınmaz ya da gizlenmez: her alan yalnızca başka bir klasör gösterir.

- Bir alan etkinken bu sistem geneli bir değişikliktir: Kaydet pencereleri ve "Masaüstü"ne yazan uygulamalar etkin alanın klasörünü kullanır.
- Özgün Masaüstü yolun bir kez `state.json`'a kaydedilir. Spaces'tan çıkmak, oturumu kapatmak ya da `uninstall.ps1` onu geri getirir. Spaces zorla kapatılır ya da çökerse bir sonraki açılış etkin alanı yeniden uygular, sonraki çıkış geri yükler.
- `C:\Users\Public\Desktop`'taki kısayollar (çoğu "tüm kullanıcılar için" kurulur, bazıları yönetici ister) her alanda görünür.
- Masaüstün OneDrive'daysa (Known Folder Move) alan başına klasör kapanır ve Spaces bunu söyler; duvar kâğıdı, Desklet ve uygulamalar çalışmaya devam eder. Spaces OneDrive ayarlarına dokunmaz.
- Explorer ikonları yeniden dizebilir; ikon konumları alan başına saklanmaz.
- Bir alanın klasörü değişirse (`"auto"` bir alanın adını değiştirdin ya da `desktop`'ı değiştirdin) eski klasör ve dosyaları yerinde kalır. Spaces eski yolu söyler; istersen dosyaları kendin taşı.

#### Desklet

[Desklet](https://github.com/akiciemir/desklet) kuruluysa `spaces[].desklet`, Desklet'in o alanda göstereceği düzenin adıdır. Spaces adı `%APPDATA%\Desklet\active_layout` dosyasına yazar; Desklet her ad için bir widget düzeni tutar. Desklet kurulu değilse bu adım atlanır. Adlandırılmış düzenler, bunu destekleyen bir Desklet sürümü ister.

#### Tile

[Tile](https://github.com/akiciemir/tile) ve Spaces birlikte çalışır: Spaces masaüstünü seçer, Tile üzerindeki pencereleri dizer. Kısayolları çakışmaz.

<a id="bilinen-sınırlar"></a>

### Bilinen sınırlar

- Duvar kâğıdı her geçişte yeniden atanır, çünkü güncel Windows 11 sürümlerinde bir uygulamanın masaüstü başına atadığı duvar kâğıdı görünmüyor. Bu yüzden Görev Görünümü önizlemelerinde her masaüstünde etkin alanın duvar kâğıdı görünür.
- Bir pencereyi başka masaüstüne taşımak (Spaces ile ya da Görev Görünümü'nde sürükleyerek) görev çubuğu düğmesini ikonsuz bırakabilir. Bu bir Windows hatası.
- Yönetici olarak çalışan pencereleri Spaces taşıyamaz, çünkü Spaces yönetici olarak çalışmaz.
- Bütün monitörler birlikte geçer; Windows'ta monitör başına masaüstü yok.
- Windows'un kayma animasyonu kalır.

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="yol-haritası"></a>

## Yol haritası

- [x] Sanal masaüstleri üzerinde `Win+1…9` alanları, pencere taşıma
- [x] Alan başına duvar kâğıdı, Masaüstü klasörü, uygulamalar
- [x] Geçiş göstergesi, tepsi, canlı config
- [ ] Alan başına Desklet düzenleri (Desklet'te adlandırılmış düzen gerekiyor)

Önerilen özelliklerin (ve bilinen sorunların) tam listesi için [açık konulara](https://github.com/akiciemir/spaces/issues) bak.

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="katkı"></a>

## Katkı

Katkılar memnuniyetle karşılanır. [CONTRIBUTING.md](CONTRIBUTING.md) dosyasına bak.

1. Projeyi fork'la
2. Özellik dalını oluştur (`git checkout -b feature/AmazingFeature`)
3. Değişiklikleri commit'le (`git commit -m 'feat: add AmazingFeature'`)
4. Dalı push'la (`git push origin feature/AmazingFeature`)
5. Pull request aç

### En çok katkı verenler:

<a href="https://github.com/akiciemir/spaces/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=akiciemir/spaces" alt="contrib.rocks image" />
</a>

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="lisans"></a>

## Lisans

GPL-3.0 lisansıyla dağıtılır. Ayrıntılar için [`LICENSE.md`](LICENSE.md) dosyasına bak.

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="iletişim"></a>

## İletişim

Emir Akıcı - [akici.is-a.dev](https://akici.is-a.dev) - [@akiciemir](https://github.com/akiciemir)

Proje bağlantısı: [https://github.com/akiciemir/spaces](https://github.com/akiciemir/spaces)

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="teşekkürler"></a>

## Teşekkürler

* [winvd / VirtualDesktopAccessor](https://github.com/Ciantic/VirtualDesktopAccessor)
* [Best-README-Template](https://github.com/othneildrew/Best-README-Template)
* [Img Shields](https://shields.io)

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

[contributors-shield]: https://img.shields.io/github/contributors/akiciemir/spaces.svg?style=for-the-badge
[contributors-url]: https://github.com/akiciemir/spaces/graphs/contributors
[forks-shield]: https://img.shields.io/github/forks/akiciemir/spaces.svg?style=for-the-badge
[forks-url]: https://github.com/akiciemir/spaces/network/members
[stars-shield]: https://img.shields.io/github/stars/akiciemir/spaces.svg?style=for-the-badge
[stars-url]: https://github.com/akiciemir/spaces/stargazers
[issues-shield]: https://img.shields.io/github/issues/akiciemir/spaces.svg?style=for-the-badge
[issues-url]: https://github.com/akiciemir/spaces/issues
[license-shield]: https://img.shields.io/github/license/akiciemir/spaces.svg?style=for-the-badge
[license-url]: https://github.com/akiciemir/spaces/blob/main/LICENSE.md
[Rust-badge]: https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white
[Rust-url]: https://www.rust-lang.org/
