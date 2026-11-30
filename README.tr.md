<p align="center">
  <img src="apps/desktop/public/dockon-logo.svg" alt="Dockon" width="260" />
</p>

<p align="center">
  <a href="README.md">English</a> | <strong>Türkçe</strong>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT Lisansı" /></a>
  <a href="https://github.com/Ideavent/dockon/releases"><img src="https://img.shields.io/github/v/release/Ideavent/dockon" alt="Son Sürüm" /></a>
  <a href="https://github.com/Ideavent/dockon/actions/workflows/ci.yml"><img src="https://github.com/Ideavent/dockon/actions/workflows/ci.yml/badge.svg" alt="CI Durumu" /></a>
  <img src="https://img.shields.io/badge/stack-Rust%20%2B%20Tauri%202-orange.svg" alt="Teknoloji: Rust + Tauri 2" />
  <img src="https://img.shields.io/badge/platforms-Windows%20%7C%20macOS-informational.svg" alt="Platformlar: Windows | macOS" />
</p>

---

# Dockon

Dockon, [Ideavent](https://ideavent.tr/) tarafından geliştirilen ve ücretsiz sunulan, Docker gerektirmeyen yerel geliştirme ortamı ve servis yöneticisidir. Projelerini tek bir masaüstü uygulamasından başlatıp durdurabilir, her proje için ayrı çalışma zamanı (runtime), web sunucusu, veritabanı ve yerel adres seçebilir, global `PATH` ayarlarını kirletmeden yerel günlükleri ve servisleri yönetebilirsin.

Dockon aktif olarak geliştiriliyor ve topluluk katkılarına açık. Hangi özelliklerin hazır olduğunu ve platformlara göre kapsamını [geliştirme durumu](docs/progress.md), [uyumluluk tablosu](docs/compatibility-matrix.md) ve [sürüm notlarından](CHANGELOG.md) inceleyebilirsin.

---

## Öne Çıkan Özellikler

- **Web Sunucuları:** Apache, Nginx, Caddy ve PHP yerleşik geliştirme sunucusu; dinamik portlu statik ve PHP-FastCGI projelerinde aşamalı hazırlık kontrolü ve otomatik geri alma (rollback) ile canlı geçiş.
- **Yan Yana Çalışma Zamanları ve SDK'lar:** PHP (+ Composer), Node.js, Python, Go, .NET SDK, Java (Eclipse Temurin JDK), Android SDK komut satırı araçları ve Flutter SDK yan yana kurulabilir; mevcut sistem araçları (Rust/Cargo dahil) açık onayla bağlanabilir. Global `PATH` değiştirilmez.
- **İzole Veritabanları ve Anlık Görüntüler (Snapshots):** Windows'ta proje bazlı izole veri dizinleri ve kimlik bilgileriyle yerleşik PostgreSQL (`17.12`) ve MySQL (`8.4.13`); SHA-256 doğrulamalı SQL anlık görüntüleri (8 MiB'a kadar) ve mevcut veritabanını ezmeden yeni veritabanına geri yükleme. İsteğe bağlı Docker/Podman konteyner sağlayıcısı da desteklenir.
- **Önbellek ve Yerel E-posta:** Yerel Windows projeleri için doğrulanmış taşınabilir Redis ve Memcached; yerel SMTP yakalama için yerleşik Mailpit (`mail.<proje>.test` 25. port, `http://mail.<proje>.test/api/v1/` API ve `http://webmail.<proje>.test` gelen kutusu).
- **Yerel `.test` Alan Adları ve HTTPS:** Yalnızca loopback üzerinde çalışan Caddy ters vekil sunucusu, özelleştirilebilir alan adı uzantısı (varsayılan `.test`), çakışma durumunda otomatik isim atama, kapsamlı OS `hosts` yardımcısı (Windows'ta çakışan Laragon kayıtlarını güvenli biçimde yorum satırına alır) ve yerel dahili CA ile proje bazlı HTTPS.
- **Proje Şablonları, Ön Ayarlar ve Araçlar:**
  - **Şablonlar:** PHP (Laravel, Symfony, CodeIgniter 4, CakePHP), Node.js/Vite (React, Vue, Svelte), Python (Django, Flask), Java (Spring Boot) ve Flutter (Android + Web).
  - **Git HTTPS İçe Aktarma:** HTTPS depolarını izole Git yapılandırmasıyla klonlar; başlatma profillerini, kilit dosyalarını ve sürüm ipuçlarını algılar.
  - **Taşınabilir `dockon.json` Ön Ayarları:** Çalışma zamanı/SDK etiketleri, görev kısayolları, e-posta, veritabanı ve SSL ayarlarını paylaşılabilir biçimde dışa/içe aktarır (parolalar ve makineye özel yollar hariç tutulur).
  - **Görevler, Sağlık Kontrolleri ve Teşhis:** Proje kapsamlı görevler (bağımlılık kurulumu, testler, Laravel kuyruk işçisi, Vite sunucusu, Flutter web/Android/AVD), eksik araç/PHP eklenti (`ext-*`) denetimleri, OSV güvenlik açığı sorguları ve Türkçe/İngilizce arayüz.

---

## Ekran Görüntüleri ve Demo

### Projeler Panosu
![Dockon Projeler Panosu](docs/screenshots/dashboard.png)

| Yeni Proje Sihirbazı | Sürümler ve Servisler |
| --- | --- |
| ![Dockon Yeni Proje Sihirbazı](docs/screenshots/project-wizard.png) | ![Dockon Sürümler ve Servisler Yöneticisi](docs/screenshots/runtimes.png) |

### Yerel `.test` Alan Adları, HTTPS ve Mailpit
![Dockon Yerel Alan Adları ve HTTPS](docs/screenshots/router-https.png)

### Hızlı Tur Demosu
![Dockon Hızlı Tur Demosu](docs/screenshots/demo.gif)

<sub>Ekran görüntüsü güncelleme rehberi için [`docs/screenshots/README.md`](docs/screenshots/README.md) dosyasına göz atabilirsin.</sub>

---

## Hızlı Başlangıç (Son Kullanıcılar)

İlk herkese açık sürüm **`v0.1.13`** [GitHub Releases](https://github.com/Ideavent/dockon/releases) üzerinden indirilebilir.

### Windows (x64)
- [GitHub Releases](https://github.com/Ideavent/dockon/releases) sayfasından NSIS kurulum dosyasını (`.exe`) ve isteğe bağlı `.sha256` özet dosyasını indir.
- Kurulum aracı uygulama dosyalarını `C:\dockon` klasörüne yerleştirir ve `C:\dockon\www` çalışma alanını oluşturur. `www` klasörü ve kullanıcı verileri kaldırma sırasında korunur.
- İlk açılışta PHP ve PHP-CGI, Apache, Nginx, Node.js/npm ile Visual C++ çalışma zamanı hazır gelir.
- **`+`** düğmesiyle yeni proje oluşturabilir veya `C:\dockon\www` altındaki mevcut bir klasörü yapılandırıp **Başlat** ile çalıştırabilirsin.

> **SmartScreen notu:** Windows kurulum dosyası şu an imzasız derlemedir; ilk çalıştırmada Windows SmartScreen uyarısı görebilirsin. Güncelleme veya kaldırma öncesinde sistem tepsisinden **Servisleri durdur ve çık** seçeneğini kullan.

### macOS (`arm64` Apple Silicon ve `x64` Intel)
- Mimarine uygun `.dmg` paketini [GitHub Releases](https://github.com/Ideavent/dockon/releases) sayfasından indirip **Dockon** uygulamasını **Applications** klasörüne sürükle.
- Paket içinde gelen PHP, Apache, Nginx, Node.js/npm ve Caddy, **Ayarlar → Sürümler ve servisler** ve proje sihirbazında doğrudan seçilebilir.

> **Paket yöneticileri (yakında):** İlk genel sürümün ardından Winget ve Homebrew Cask kurulumları eklenecektir.

---

## Kaynaktan Derleme ve Geliştirme

### Gereksinimler
- Kararlı **Rust** araç zinciri (`rustfmt` ve `clippy` dahil)
- **Node.js** 24+ ve **pnpm** `11.25.0`
- İşletim sistemine uygun resmi [Tauri 2 gereksinimleri](https://v2.tauri.app/start/prerequisites/)

### Windows Geliştirme Ortamı

PowerShell üzerinden depo kök dizininde:

```powershell
# Yerel .tools/ altındaki Rust araç zincirini kullanıyorsan:
. .\scripts\Enter-Dev.ps1

pnpm install --frozen-lockfile
pnpm build
cargo build --workspace
pnpm desktop
```

Örnek bir manifest oluşturup içe aktarmak için:

```powershell
.\scripts\New-SampleManifest.ps1
```

Uygulamada **Menü → Manifest içe aktar** üzerinden dönen yolu yapıştırabilirsin.

### Doğrulama ve Test Komutları

```powershell
pnpm build
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
node scripts/smoke.mjs
node scripts/project-smoke.mjs
node scripts/runtime-smoke.mjs
node scripts/router-smoke.mjs
node scripts/ui-smoke.mjs
node scripts/desktop-smoke.mjs
```

- Duman testleri (`smoke.mjs` vb.) izole geçici veri dizini kullanır; gerçek sistem `hosts` dosyasını veya global `PATH` ayarını değiştirmez.
- `ui-smoke.mjs` ve `desktop-smoke.mjs` testleri Vite geliştirme sunucusunun (`pnpm dev`) çalışıyor olmasını bekler.
- `runtime-smoke.mjs` resmi Node LTS sürümünü indirip özet doğrulaması yapar; `DOCKON_EXTENDED_RUNTIMES=1` ile PHP/.NET/Go/Caddy indirmeleri de doğrulanabilir.

### Kurulum Paketlerini Derleme
- **Windows x64 NSIS:** PowerShell'den `./scripts/Build-WindowsInstaller.ps1` komutunu çalıştır. Çıktı ve `.sha256` dosyası `target/x86_64-pc-windows-msvc/release/bundle/nsis/` dizinine yazılır.
- **macOS DMG:** Homebrew ve Xcode Command Line Tools kurulu bir Mac'te:
  ```sh
  pnpm install --frozen-lockfile
  APPLE_SIGNING_IDENTITY=- bash scripts/build-macos-installer.sh
  ```
  DMG çıktısı `target/<target>/release/bundle/dmg/` dizinine yazılır.

---

## Katkıda Bulun

Detaylı katkı yönergeleri için [Katkı Rehberi](CONTRIBUTING.md) ve [Davranış Kuralları](CODE_OF_CONDUCT.md) belgelerine göz atabilirsin:

- **Hata bildir.** GitHub'da bir [issue](https://github.com/Ideavent/dockon/issues) aç. Dockon sürümünü, işletim sistemini, hatayı tekrar oluşturma adımlarını ve beklediğin sonucu ekle.
- **Özellik öner.** Çözmek istediğin sorunu ve özelliğin hangi iş akışında işe yarayacağını bir issue'da anlat.
- **Kod veya dokümantasyon katkısı gönder.** Değişikliğini ayrı bir dalda yap, ilgili kontrolleri çalıştır ve bir [pull request](https://github.com/Ideavent/dockon/pulls) aç. Açıklamada neyi değiştirdiğini ve nasıl doğruladığını belirt.

---

## Güvenlik ve Mimari Belgeler

- **Güvenlik Politikası:** Güvenlik açıklarını özel olarak bildirmek için [SECURITY.md](SECURITY.md) dosyasını incele.
- **Sürüm Notları:** [CHANGELOG.md](CHANGELOG.md)
- **Mimari Karar Kayıtları (ADR):** [`docs/adr/`](docs/adr/)
- **Ekran Görüntüsü Rehberi:** [`docs/screenshots/README.md`](docs/screenshots/README.md)

---

## İletişim

Proje hakkında soruların için [alpay@ideavent.tr](mailto:alpay@ideavent.tr) adresine yazabilirsin.

## Lisans

Dockon kaynak kodu [MIT Lisansı](LICENSE) kapsamında sunulur (`Copyright (c) 2026 Ideavent`). Üçüncü taraf bileşenler kendi lisanslarına tabidir.
