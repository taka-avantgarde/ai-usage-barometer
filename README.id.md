🇬🇧 [English](README.md) · 🇯🇵 [日本語](README.ja.md) · 🇪🇸 [Español](README.es.md) · 🇸🇦 [العربية](README.ar.md) · 🇫🇷 [Français](README.fr.md) · 🇩🇪 [Deutsch](README.de.md) · 🇨🇳 [简体中文](README.zh.md) · 🇰🇷 [한국어](README.ko.md) · 🇧🇷 [Português](README.pt.md) · 🇳🇱 [Nederlands](README.nl.md) · 🇮🇹 [Italiano](README.it.md) · 🇻🇳 [Tiếng Việt](README.vi.md) · 🇮🇩 Bahasa Indonesia · 🇹🇭 [ไทย](README.th.md)

# 🎚️ AI Usage Barometer

**Pantau Claude, Codex, dan Gemini secara sekilas dalam waktu nyata di 3 tempat Mac: bilah menu, ikon Dock, dan bilah mengambang.**

| Layanan AI | Warna | Sumber yang didukung |
|:---|:---|:---|
| **Claude** | ![#C66D28](assets/colors/claude-healthy.svg) `#C66D28` | Claude Code (API penggunaan OAuth & Rantai Kunci) |
| **Codex** | ![#1A8BA6](assets/colors/codex-healthy.svg) `#1A8BA6` | Codex CLI & token web (`5h` & `1w`) |
| **Gemini** | ![#158F6A](assets/colors/gemini-healthy.svg) `#158F6A` | Google Antigravity Desktop & IDE (`5h` & `1w`) |

<img src="assets/hero.svg" alt="AI Usage Barometer di bilah menu, ikon Dock, dan bilah mengambang" width="725">

## ⚡ Instalasi — tempel satu baris ini di Terminal

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install-app.sh)"
```

Itu aplikasinya. Tanpa Homebrew, tanpa Xcode. macOS 13 atau lebih baru. Saat pertama dijalankan ia menanyakan mau ditaruh di mana — bilah menu, ikon Dock, atau bilah mengambang — dan Anda bisa mengubahnya kapan saja dari menunya.

Windows (PowerShell — Windows 10/11, `.exe` asli tunggal, baki sistem / bilah tugas / bilah mengambang):

```powershell
irm https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install.ps1 | iex
```

## Satu item di bilah menu

Claude, Codex, dan Gemini berbagi satu item, dipisahkan garis tipis. Bilah bergaya baterai: **bagian terisi adalah kapasitas tersisa**, ekor bertitik adalah yang sudah terpakai. Persentase juga menunjukkan sisa.

```text
5h ███░·  1w ██░░·  │  5h ████·  1w ███░·  │  5h ████·  1w ███░·
└──── Claude ────┘     └───── Codex ─────┘     └──── Gemini ────┘
```

Bilah menu digambar secara native pada resolusi Retina (2x) sehingga tiap layanan mempertahankan warnanya dalam satu item.

Ketiga palet memakai warna jenuh dengan kontras tinggi: Claude menggunakan
oranye, Codex sian, dan Gemini hijau zamrud. Saat tersisa 11–30%, warna peringatan mencampurkan
oranye atau lumut; saat tersisa 10% atau kurang, warna kritis mencampurkan merah cerah atau mirah delima.
Codex mempertahankan unsur biru kuat pada kedua campuran:

| Tahap | Pemakaian | Claude | Codex | Gemini |
|---|---:|---|---|---|
| normal | 0–69% terpakai | ![#C66D28](assets/colors/claude-healthy.svg) `#C66D28` | ![#1A8BA6](assets/colors/codex-healthy.svg) `#1A8BA6` | ![#158F6A](assets/colors/gemini-healthy.svg) `#158F6A` |
| peringatan | 70–89% terpakai | ![#B65A1E](assets/colors/claude-warning.svg) `#B65A1E` | ![#52768A](assets/colors/codex-warning.svg) `#52768A` | ![#5E7B3A](assets/colors/gemini-warning.svg) `#5E7B3A` |
| kritis | 90–100% terpakai | ![#C52E22](assets/colors/claude-critical.svg) `#C52E22` | ![#783F78](assets/colors/codex-critical.svg) `#783F78` | ![#8C3B5A](assets/colors/gemini-critical.svg) `#8C3B5A` |

## Pengaturan

Klik bilah lalu pilih **⚙ Display settings**. Panel pengaturan tetap terbuka sehingga beberapa opsi dapat diubah berurutan tanpa membukanya lagi setelah setiap klik. Menekan **Save** menerapkan perubahan secara instan (0ms), dan **Refresh now** langsung melewati cache lokal (`--force`) untuk mengambil kuota terbaru.

Antarmuka aplikasi hanya tersedia dalam bahasa Inggris. Dokumentasi GitHub ini tetap tersedia dalam 14 bahasa.

| Pengaturan | Efek |
|---|---|
| **Claude** (`ON` / `OFF`) | Tampilkan atau sembunyikan Claude sepenuhnya (berlaku untuk `5h` dan `1w`) |
| **Claude `5h`** + **`%`** | Tampilkan atau sembunyikan jendela 5 jam dan persentasenya |
| **Claude `1w`** + **`%`** | Tampilkan atau sembunyikan jendela 1 minggu (7d) dan persentasenya |
| **Codex** (`ON` / `OFF`) | Tampilkan atau sembunyikan Codex sepenuhnya (berlaku untuk `5h` dan `1w`) |
| **Codex `5h`** + **`%`** | Tampilkan atau sembunyikan jendela 5 jam (Codex 5h) dan persentasenya |
| **Codex `1w`** + **`%`** | Tampilkan atau sembunyikan jendela 1 minggu (Codex 7d) dan persentasenya |
| **Gemini** (`ON` / `OFF`) | Tampilkan atau sembunyikan Gemini sepenuhnya (berlaku untuk `5h` dan `1w`) |
| **Gemini `5h`** + **`%`** | Tampilkan atau sembunyikan jendela 5 jam (`5h`) dan persentasenya |
| **Gemini `1w`** + **`%`** | Tampilkan atau sembunyikan jendela 1 minggu (`1w` / 7d) dan persentasenya |
| **Penempatan** (`Menu bar` / `Dock icon` / `Floating bar`) | Pilih kombinasi apa pun dari ketiga lokasi tampilan |
| **Interval pembaruan** (`1m` / `3m` / `5m`) | 1 menit, 3 menit, atau 5 menit |

Saat semua meter disembunyikan, item netral `AI …` tetap tersedia untuk membuka pengaturan. Warna hanya ditentukan oleh bilah yang tampil. Pengaturan tersimpan di `~/.cache/claude-codex-bar/` dan bertahan setelah pembaruan.

Saat Claude, Codex, atau Gemini dinonaktifkan, pembaruan data untuk layanan tersebut dihentikan. Pengaturan `5h`, `1w`, dan persentase tetap terlihat redup serta terkunci; nilai sebelumnya dipulihkan saat layanan diaktifkan kembali.

Jika jendela `5h` dan `1w` suatu layanan sama-sama tidak dicentang, layanan beserta galatnya disembunyikan sepenuhnya dan sumber datanya tidak diakses.

Aplikasi memeriksa GitHub Releases secara otomatis setiap 15 menit dan memperbarui di latar belakang (Universal Binary untuk Apple Silicon dan Intel Mac) saat rilis baru diterbitkan.

## Aplikasinya — pilih tempatnya

Bilah menu tidak selalu tersedia. Di sebagian Mac, item status ditaruh di luar
layar dan tidak pernah digambar, dan di samping poni bisa jadi memang tidak ada
ruang. Aplikasi menaruh pengukur yang sama di tempat yang Anda pilih.

| Tempat | Keterangan |
|---|---|
| **Bilah menu** | Item status milik aplikasi sendiri, satu baris |
| **Ikon Dock** | Ikon Dock itu sendiri menjadi pengukurnya. Tidak memakan layar |
| **Bilah mengambang** | Bilah kecil yang selalu di depan. Seret ke mana saja |

Ketiganya berdiri sendiri — nyalakan kombinasi apa pun. Klik kanan pada bilah,
ikon Dock, atau item bilah menu untuk membuka pengaturan: tiap layanan nyala
atau mati, persentase, tempatnya, dan **Details…** untuk panel berisi waktu
pemulihan.

Mematikan satu pengukur mengembalikan lebarnya: itemnya menyusut pas dengan sisa isinya, dan bilah menu mendapat selisihnya.

Panah oranye berarti ada pembaruan yang menunggu. **Update to vX.Y.Z** di menu yang sama memasangnya di tempat.

Satu baris saja, tanpa Xcode. macOS 13 atau lebih baru.

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install-app.sh)"
```

Aplikasi ini sudah ditandatangani dan dinotarisasi Apple, jadi langsung bisa dibuka setelah diunduh — tanpa peringatan, tanpa klik kanan.

Atau jalankan dari kode sumber, dan untuk itu Xcode memang diperlukan:

```bash
git clone https://github.com/taka-avantgarde/ai-usage-barometer.git
cd ai-usage-barometer/app && swift run
```

## Sumber data

**Claude** dibaca dari endpoint OAuth `api.anthropic.com/api/oauth/usage`, memakai token yang sudah disimpan Claude Code di Keychain macOS (`Claude Code-credentials`, atau `~/.claude/.credentials.json`). Tidak ada penulisan ke keduanya, dan token hanya meninggalkan Mac dalam permintaan ke Anthropic. Saat pertama kali, pilih **Selalu Izinkan**.

Hasil disimpan sementara selama interval, jadi endpoint dipanggil paling banyak sekali per interval. Jika gagal, nilai valid terakhir tetap ditampilkan.

**Codex** dibaca dari pembantu lokal `codex-usage.sh` di `.ai-usage-barometer/`. Ini melacak jendela `5h` dan `1w` (`7d`) dalam urutan `5h → 1w` (bahkan saat jendela 5 jam belum digunakan).

**Gemini** dibaca dari pembantu lokal `gemini-usage.sh` yang dibundel dengan aplikasi. Ini mendukung Antigravity Desktop App 2.x (`~/.gemini/antigravity/daemon/*.json`) dan Antigravity IDE (termasuk Gemini 4 dan Gemini 3.8), membaca jendela `5h` dan `1w` dalam urutan `5h → 1w` secara lokal melalui Connect RPC (`RetrieveUserQuotaSummary` / `GetUserStatus`), SQLite (`state.vscdb`), dan fallback cache atomik tanpa panggilan API eksternal atau penulisan kredensial.

## Pemecahan masalah

**Muncul peringatan Claude.** Buka menu dropdown untuk melihat alasannya. *Sign in to Claude Code again* berarti token OAuth kedaluwarsa — masuk ulang lewat CLI Claude Code atau ekstensi IDE. **Ini bukan aplikasi desktop Claude**: masuk ke Claude.app tidak memperbarui token ini. *Rate limited* akan hilang sendiri; aplikasi menunggu 15 menit dan menampilkan sisa waktu.

**Muncul peringatan Codex.** Pembantu tidak ada atau Codex belum menghasilkan data. Jalankan ulang pemasang lalu gunakan Codex CLI sekali.

**Gemini menampilkan peringatan.** Antigravity belum dijalankan atau pembantu lokal sedang menunggu data. Buka Antigravity Desktop atau Antigravity IDE, lalu klik **Refresh now**.

**Keterbacaan bilah menu pada wallpaper terang atau gelap.** Aplikasi menggambar permukaan bilah menu secara native pada resolusi Retina (2x) di atas latar arang gelap `#20252B`, sehingga ketiga palet tetap tajam di mode terang maupun gelap macOS.

## Copot pemasangan

```bash
curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/uninstall.sh | bash
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/uninstall.ps1 | iex
```

## Lisensi

[MIT](LICENSE) © 2026 Takayuki Miyano · Atlas Associates Inc.
