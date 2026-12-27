# Design System & UX Architecture — Rutr

**Versi Dokumen:** 1.0  
**Prinsip Desain:** *Clean, Ringan, Familiar bagi Pengguna WinBox, & Enak Direkam untuk Konten*  
**Tema:** Dark Mode (utama untuk sesi belajar panjang) & Light Mode (ideal untuk proyektor kelas/cetak)  

## 1. Tujuan Pengalaman Pengguna (UX Goals)

1. **Paham dalam 30 Detik:** Pengguna pemula yang terbiasa dengan Cisco Packet Tracer atau WinBox langsung mengenali letak katalog perangkat, kabel, tombol *Play/Simulation*, dan tombol **Kolaborasi**.
2. **Creator-Friendly:** Animasi aliran paket, indikator sinyal nirkabel, dan jendela *floating* harus bersih, kontras tinggi, dan estetik ketika direkam untuk video pendek maupun tutorial panjang.
3. **Offline-First yang Jelas:** Status *Offline / Online* selalu terlihat halus tanpa mengganggu; tidak ada pop-up error koneksi saat pengguna sedang bekerja offline.
4. **Fokus Canvas:** Minimal 70% ruang layar adalah area topologi yang lega.

## 2. Identitas Visual & Palet Warna (Design Tokens)

Gunakan satu warna aksen utama yang tegas agar mudah dikenali dan selaras dengan nuansa jaringan modern, dipadukan dengan kode warna status yang konsisten.

| Token Semantik | Dark Mode | Light Mode | Penggunaan |
| :--- | :--- | :--- | :--- |
| `--bg-canvas` | `#0F1419` (dengan grid titik halus) | `#F4F6F9` (dengan grid titik halus) | Latar belakang editor topologi |
| `--bg-surface` | `#171E26` | `#FFFFFF` | Sidebar, toolbar, jendela *floating* |
| `--bg-elevated` | `#1F2933` | `#EEF2F6` | Hover state, dropdown, panel aktif |
| `--border-subtle` | `#2B3642` | `#D7DFE7` | Garis pemisah tipis |
| `--text-primary` | `#E8EEF5` | `#141B22` | Judul, label perangkat, isi utama |
| `--text-secondary` | `#94A3B8` | `#526273` | Subtitle, metadata, label port |
| `--accent-primary` | `#38BDF8` (Cyan/Biru Jaringan) | `#0284C7` | Tombol utama, kabel terpilih, *active tab* |
| `--status-up` | `#22C55E` (Hijau) | `#16A34A` | Link *up*, paket `accept`, status online |
| `--status-warn` | `#F59E0B` (Kuning/Oranye) | `#D97706` | Sinyal RSSI lemah, *NAT/mangle*, komentar terbuka |
| `--status-down` | `#EF4444` (Merah) | `#DC2626` | Link *down*, paket `drop`, error konfigurasi |
| `--flow-packet` | `#A78BFA` (Ungu) | `#7C3AED` | Sorotan animasi PDU / *Simulation Mode* |

### Tipografi
- **UI & Label:** `Inter` (bundled lokal) — bobot 400 (isi), 500 (label/menu), 600 (judul panel).
- **CLI, IP Address & Log:** `JetBrains Mono` (bundled lokal) — memastikan perataan kolom tabel IP, *export* `.rsc`, dan teks terminal tetap rapi.
- **Ukuran Minimal:** Teks isi UI `13px`, label node `11.5px`, kode CLI `12.5px` (dapat diperbesar pengguna dengan `Ctrl + / -`).

## 3. Tata Letak Layar Utama (Spatial Layout)

| Zona Layar | Posisi & Ukuran Default | Isi Utama |
| :--- | :--- | :--- |
| **Top Bar** | Atas, tinggi `48px` | Logo/nama proyek (`.mkt`), `Undo/Redo`, switch mode (`Realtime` / `Simulation`), indikator `Offline/Online`, tombol **`Kolaborasi`**, dan tombol `Export .rsc` / `Settings` |
| **Device & Media Dock** | Kiri, lebar `240px` (*collapsible*) | Tab kategori cakupan: **`PAN`**, **`LAN`**, **`WLAN`**, **`MAN`**, **`WAN`**, plus bagian **Kabel/Medium** & **Template Cepat** |
| **Topology Canvas** | Tengah (seluruh sisa layar) | Area *drag-and-drop*, kabel/medium, *coverage ring*, *multi-cursor* kolaborator, pin komentar, dan indikator *Packet Flow* |
| **Simulation Bar** | Bawah canvas (muncul di mode *Simulation*) | Kontrol *Play/Pause/Back/Step*, pengatur kecepatan animasi, filter protokol (ARP/DHCP/ICMP/DNS/NAT/OSPF), dan tombol *Add Test Packet* |
| **Inspector / Collab Drawer** | Kanan, lebar `300px` (*collapsible*) | Tab kontekstual: **`Properties`** (info node/port/kabel), **`PDU Inspector`** (header paket), **`Komentar`**, dan **`Aktivitas`** |

## 4. Desain Simbol Visual: Perangkat, Kabel & Sinyal (PAN–WAN)

### 4.1 Gaya Ikon Perangkat
- Ikon vektor SVG flat/isometrik bersih dengan kontras kuat di *Dark Mode* maupun *Light Mode*.
- Setiap node memiliki **3 indikator ringkas** di sekelilingnya:
  1. Titik status perangkat (aktif / terkunci *lock* / error).
  2. Label nama & IP ringkas (opsional *toggle*).
  3. *Badge* avatar mini saat seorang kolaborator sedang membuka WinBox/CLI perangkat tersebut.

### 4.2 Diferensiasi Visual Media & Link
- **Copper RJ45 (Ethernet):** Garis solid dengan titik indikator hijau/merah di masing-masing ujung port.
- **Fiber Optic (SMF/MMF):** Garis solid tipis warna oranye/kuning terang (*glow* halus saat aktif).
- **Wireless (WLAN / PtP):** Garis putus-putus dengan label sinyal `dBm` kecil saat di-*hover*.
- **PAN (Bluetooth / Zigbee / LoRa):** Garis titik-titik lembut warna biru muda/ungu beserta *radius* jangkauan tipis saat dipilih.
- **Seluler (4G/5G ke Cell Tower):** Garis gelombang tipis / indikator bar sinyal.
- **VPN Tunnel (WireGuard / IPsec / L2TP):** Garis lengkung ganda semi-transparan di atas jalur WAN.

### 4.3 Validasi Port Secara Visual (Tanpa Frustrasi)
- Saat pengguna sedang menarik kabel dari port tertentu (misal `sfp1`), **semua port yang kompatibel di canvas otomatis menyala terang**, sementara port yang tidak cocok meredup.
- Jika dilepas di port yang tidak cocok, muncul *tooltip* singkat yang mendidik: *“Port `ether1` (RJ45) tidak cocok dengan kabel Fiber — gunakan port SFP atau tambahkan Media Converter.”*

## 5. Desain Jendela *Floating* (Mirip WinBox & Terminal CLI)

- Klik dua kali pada node router membuka **jendela *floating*** yang bisa digeser, diubah ukurannya, di-*minimize* ke bar bawah, dan dibuka banyak jendela sekaligus.
- **Struktur Menu Kiri** mengikuti alur yang sudah akrab di perangkat RouterOS: `Interfaces`, `Bridge`, `Wireless`, `PPP`, `IP` (`Addresses`, `DHCP`, `DNS`, `Firewall`, `Routes`, `Pool`, `Hotspot`), `Queues`, `Routing`, `Tools`, `System`, dan `New Terminal`.
- **Panel `New Terminal`** menggunakan `xterm.js` dengan tema warna kontras tinggi, tombol bantu *Tab Completion* / salin ekspor, serta indikator kecil jika sedang dalam mode *Shared CLI*.
- **Visualisasi Firewall Packet Flow:** Tombol pintas di jendela Firewall membuka diagram alir paket yang menyala mengikuti rule mana yang menangkap paket (`prerouting` → `NAT` → `mangle` → `forward` → `postrouting`).

## 6. Desain Khusus Fitur **KOLABORASI** (Online-Only)

### 6.1 Status Tombol `[Kolaborasi]` di Top Bar
- **Saat Offline:** Tombol berwarna netral dengan ikon awan tercoret dan *tooltip*: *“Hubungkan internet untuk membagikan link & berkolaborasi real-time.”* Klik pada tombol tetap membuka pesan ramah yang menjelaskan bahwa simulasi lokal tetap 100% aktif.
- **Saat Online (Belum Berbagi):** Tombol menonjol warna `--accent-primary` bertuliskan **`Kolaborasi`**.
- **Saat Sesi Aktif:** Tombol menampilkan tumpukan avatar kecil peserta yang sedang bergabung + indikator hijau *Live*.

### 6.2 Modal `[Kolaborasi]` (Ringkas & Mirip Figma/Canva)
1. **Header:** Judul proyek + tombol **Tutup**.
2. **Kontrol Izin Link:** Dropdown satu klik (`Viewer` | `Commenter` | `Editor` | `Fork / Template`).
3. **Salin Link & QR Code:** Tautan pendek siap salin (`rutr://join/<code>` & tautan web) plus QR Code untuk ditampilkan di proyektor.
4. **Daftar Peserta Aktif:** Nama, warna kursor, peran masing-masing, serta tombol **Follow / Spotlight** (bagi *Owner/Host*).
5. **Pengaturan Cepat:** *Toggle* **Kunci Perangkat Inti**, **Mode Shared CLI / Read-Only Watch**, dan tombol **Simpan Salinan (`.mkt`)** / **Akhiri Sesi**.

### 6.3 Interaksi Kolaboratif di Canvas
- **Multi-Cursor:** Kursor panah berwarna + label nama singkat peserta yang melayang halus tanpa menutupi teks port.
- **Pin Komentar:** Klik ikon komentar di canvas → tempel pada node, kabel, atau rule Firewall. Pin berwarna kuning saat *Open* dan meredup/hijau saat *Resolved*.
- **Activity Feed Ringkas:** Daftar kronologis 1 baris per aksi (*“Sari menambahkan VLAN 20 di `Switch-01` — 1 mnt lalu”*) lengkap dengan tombol **`Pulihkan Versi`** di tab *Checkpoint*.

## 7. Standar Aksesibilitas & Ramah Pemula

- **Pintasan Keyboard Inti:** `Ctrl+Z` / `Ctrl+Y` (*undo/redo*), `Ctrl+S` (simpan `.mkt`), `Delete` (hapus node/kabel terpilih), `Space + Drag` (*pan* canvas), `Escape` (batalkan penarikan kabel).
- **Onboarding 60 Detik:** Saat aplikasi dibuka pertama kali, tampil layar awal ringkas berisi tombol **`Buat Proyek Baru`** dan 3–4 kartu *template* populer (*RT/RW Net Dasar*, *LAN + DHCP + NAT*, *Wi-Fi & VLAN*, *Lab Kolaborasi*).
- **Pesan Error yang Membantu:** Hindari pesan teknis mentah; selalu jelaskan penyebab dan 1 langkah perbaikan (contoh: bukan `Error: Invalid route`, melainkan *“Gateway `192.168.1.1` tidak berada dalam subnet interface mana pun.”*).
