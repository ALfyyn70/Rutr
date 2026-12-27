# Technical Stack & Architecture Document — Rutr

**Versi Dokumen:** 1.0  
**Arsitektur:** *Local-First Pure Simulation* (Desktop Offline) + *Online-Only CRDT Collaboration Relay*  
**Target Distribusi:** Windows (`.exe` *portable*) & Linux (`.AppImage`) — dengan jalur siap pakai ke Web/PWA  

## 1. Keputusan Arsitektur Inti

| Keputusan | Pilihan | Alasan Utama |
| :--- | :--- | :--- |
| **Model Simulasi** | **Simulasi Murni (Rust Engine)** | Nol dependensi VM/QEMU, RAM sangat ringan, mendukung *PDU step-by-step* & visualisasi *Firewall Packet Flow* |
| **Shell Desktop** | **Tauri v2** | Installer kecil (~10–25 MB), jauh lebih hemat RAM dibanding Electron, build *native* Windows & Linux, mendukung *deep link* |
| **UI Framework** | **Svelte 5 + TypeScript** | Tanpa *Virtual DOM*, reaktivitas sangat cepat untuk pembaruan *real-time* (sinyal RSSI, *traffic counter*, *multi-cursor*) |
| **Engine Canvas** | **Konva.js** (atau **PixiJS** untuk skala besar) | Render 60 FPS berbasis Canvas 2D/WebGL untuk ratusan node PAN–WAN dan animasi paket tanpa membebani DOM |
| **Model Kolaborasi** | **Online-Only CRDT (`Loro` / `Yjs`) via WebSocket Relay** | Bebas konflik (*conflict-free*), *payload* sangat kecil (delta konfigurasi saja), tanpa perlu *LAN hosting* / *mDNS* / *firewall prompt* |

## 2. Stack Frontend (UI & Interaktivitas)

| Komponen | Teknologi | Peran |
| :--- | :--- | :--- |
| Build Tool & Bundler | **Vite** | Compile cepat, *asset bundling* 100% offline |
| UI Framework | **Svelte 5 (Runes)** | State reaktif super ringan untuk editor, tabel WinBox, dan toolbar |
| Styling | **TailwindCSS** | Desain konsisten, mendukung *Dark Mode* & *Light Mode* |
| Topology Canvas | **Konva.js** (opsi migrasi: **PixiJS**) | Drag-and-drop node, kabel kurva, *snap-to-grid*, *coverage ring*, *multi-select*, animasi paket |
| Terminal Emulator | **xterm.js** | Konsol CLI RouterOS (*tab completion*, riwayat, *Shared CLI*) dan terminal PC/Server |
| Floating Window Manager | Komponen kustom Svelte (drag/resize/z-index) | Pengalaman banyak jendela terbuka bersamaan mirip WinBox |
| State Management | Svelte 5 `$state` stores + sinkronisasi IPC | Menyimpan posisi kamera, jendela aktif, *selection*, dan status mode offline/online |
| Ikon & Font | Bundled SVG + Font lokal (*Inter* & *JetBrains Mono*) | Wajib *offline-ready*, tidak memanggil CDN eksternal |

## 3. Stack Core Desktop & Simulation Engine (Rust)

| Lapisan | Teknologi / Crate Konseptual | Peran |
| :--- | :--- | :--- |
| Desktop Runtime | **Tauri v2** (`tauri`, `tauri-plugin-fs`, `tauri-plugin-dialog`, `tauri-plugin-deep-link`) | Jembatan UI ↔ Rust, buka/simpan `.mkt`, registrasi skema `rutr://join/<code>` |
| Simulation Core | **Rust murni** (crate terpisah `sim-core`) | Terisolasi dari Tauri agar kelak bisa dikompilasi ke **WebAssembly (`wasm-bindgen`)** untuk versi Web/PWA |
| Penyimpanan Lokal | **SQLite** (via `rusqlite` / `sqlx`) | Riwayat file terbaru, katalog perangkat, progres skenario, dan pengaturan aplikasi |
| Format File Proyek | **ZIP + JSON + `.rsc`** (`zip`, `serde`, `serde_json`) | Mengemas & mengekstrak file proyek **`.mkt`** |
| CRDT Engine | **Loro** (Rust-native, kompatibel WASM) atau **Yjs** (JS/TS) | Sinkronisasi *real-time* state topologi, kabel, konfigurasi, dan pin komentar |
| Klien Jaringan Online | **tokio-tungstenite** (WebSocket TLS/WSS) + **reqwest** (HTTPS) | Deteksi status online, upload/download snapshot, dan relay *delta* kolaborasi |

## 4. Stack Backend Kolaborasi (Online-Only)

> Backend **tidak menjalankan simulasi paket**. Tugasnya murni sebagai *relay* sinkronisasi ringan, manajemen tautan berbagi, dan penyimpanan *snapshot* proyek.

| Komponen | Teknologi | Peran |
| :--- | :--- | :--- |
| Relay & REST API | **Go** (Fiber/Gin + Gorilla/Coder WebSocket) atau **Rust** (Axum + Tokio) | Mengelola *room* kolaborasi, broadcast *delta* CRDT, *multi-cursor presence*, *Shared CLI*, dan *Follow Presenter* |
| Database Metadata | **PostgreSQL** | Akun opsional, daftar link berbagi, izin (`viewer`/`commenter`/`editor`/`fork`), metadata *checkpoint*, dan *log aktivitas* |
| Session & Pub/Sub | **Redis** | State *room* aktif, *rate limiting*, dan koordinasi antar-node jika backend di-*scale* horizontal |
| Object Storage | **Cloudflare R2 / MinIO / AWS S3** | Menyimpan *snapshot* proyek `.mkt` dan *checkpoint* versi besar |
| Infrastruktur | Container Docker di VPS / Cloud + Reverse Proxy (Caddy/Nginx + TLS otomatis) | Deployment hemat biaya dan HTTPS/WSS wajib |

## 5. Prinsip Sinkronisasi: State vs. Simulasi

| Kategori Data | Dikirim Lewat Jaringan Saat Kolaborasi? | Keterangan |
| :--- | :--- | :--- |
| Koordinat node, label, area/grup | **Ya (CRDT Delta)** | Ukuran sangat kecil, konflik posisi terselesaikan otomatis |
| Daftar kabel, port, & tipe medium (PAN–WAN) | **Ya (CRDT Delta)** | Termasuk status *lock* oleh Host/Owner |
| Konfigurasi perangkat (IP, VLAN, NAT, Firewall, Routing, dll.) | **Ya (CRDT Delta)** | Perubahan satu baris rule langsung disinkronkan |
| Kursor, nama peserta, perangkat aktif, *Follow* viewport | **Ya (Ephemeral Presence)** | Tidak disimpan ke database, hanya di-*broadcast* saat aktif |
| Pin komentar & status *Open/Resolved* | **Ya (CRDT / API)** | Disimpan di snapshot proyek |
| Animasi PDU, ARP cache dinamis, `ping`/`traceroute` lokal | **Tidak** | Dihitung lokal secara **deterministik** oleh `sim-core` Rust di tiap perangkat peserta |

## 6. Spesifikasi Format File Proyek (`.mkt`)

File `.mkt` adalah arsip ZIP standar agar ringan, portabel, dan mudah diperiksa:

```text
lab-rt-rw-net.mkt (ZIP)
├── manifest.json       # Versi skema, nama lab, pembuat, tanggal, cakupan (PAN-WAN)
├── topology.json       # Daftar node, koordinat, area/grup, status lock, daftar link/medium
├── comments.json       # Pin komentar, anchor (node/link/ruleId), status open/resolved
├── checkpoints/        # Snapshot riwayat versi penting (opsional)
└── configs/
    ├── router-core.rsc # Ekspor konfigurasi gaya RouterOS per perangkat
    ├── switch-01.rsc
    └── pc-client-1.json
```

### Contoh Skema Minimal `Node` & `Link` (`topology.json`)

```json
{
  "schemaVersion": "1.0",
  "nodes": [
    {
      "id": "rtr-1",
      "type": "router_os",
      "model": "generic_router_5port",
      "tier": "LAN",
      "label": "R-Core",
      "x": 320,
      "y": 180,
      "locked": false,
      "ports": [
        { "id": "ether1", "portType": "rj45", "poe": "in", "status": "up" },
        { "id": "sfp1", "portType": "sfp", "status": "up" },
        { "id": "wlan1", "portType": "wifi_24", "txPowerDbm": 20, "channel": 6 }
      ]
    }
  ],
  "links": [
    {
      "id": "lnk-1",
      "from": { "nodeId": "rtr-1", "portId": "ether1" },
      "to": { "nodeId": "isp-1", "portId": "ether1" },
      "medium": "copper_cat6",
      "props": { "speedMbps": 1000, "maxDistanceM": 100, "latencyMs": 1, "packetLossPct": 0 }
    }
  ]
}
```

## 7. Struktur Monorepo

```text
network-sim/
├── apps/
│   ├── desktop/              # Tauri v2 + Svelte 5 + Konva.js + xterm.js
│   │   ├── src/              # UI, Canvas, WinBox-like windows, Collaboration panel
│   │   └── src-tauri/        # Command IPC, SQLite, .mkt FS, Deep Link, WSS client
│   └── sync-server/          # Backend Kolaborasi Online-Only (Go atau Rust)
├── crates/
│   ├── sim-core/             # Pure Rust engine (L1-L4, Firewall Flow, PAN-WAN medium)
│   ├── routeros-parser/      # Parser & formatter sintaks CLI + ekspor/impor .rsc
│   └── project-schema/       # Definisi struct & validasi schema .mkt + validasi port/kabel
├── assets/
│   ├── icons/                # SVG ikon perangkat PAN, LAN, WLAN, MAN, WAN
│   └── templates/            # File .mkt bawaan (offline templates)
└── docs/
    ├── prd.md
    ├── tech-stack.md
    ├── design.md
    └── task.md
```

## 8. Strategi Packaging & Distribusi (*Zero-Setup*)

| Target OS | Format Rilis | Catatan Penting |
| :--- | :--- | :--- |
| **Windows 10/11 (x64)** | `.exe` *portable* (opsi tambahan `.msi`) | Memakai **WebView2** bawaan Windows 11 (umumnya sudah ada di Windows 10 via update). Daftarkan handler *deep link* opsional. |
| **Linux (x64)** | **`.AppImage`** (opsi tambahan `.deb`) | Universal untuk Ubuntu, Fedora, Debian, Arch. Uji render WebView (`webkit2gtk`) pada animasi canvas 60 FPS. |
| **Web / PWA (Fase Lanjut)** | Static HTML/JS + `sim-core.wasm` | Menggunakan komponen UI Svelte 5 & `sim-core` yang sama untuk *hook* viral *zero-install*. |

## 9. Aspek Keamanan & Keandalan

- **Validasi Input & Skema:** Semua file `.mkt` dan skrip `.rsc` yang dibuka dari luar atau *cloud* divalidasi ketat terhadap batas ukuran dan skema JSON agar mencegah *crash* atau *path traversal* saat ekstraksi ZIP.
- **Keamanan Ruang Kolaborasi:** Token tautan acak berentropi tinggi, dukungan masa berlaku link, kontrol izin divalidasi di sisi server (pengguna *Viewer* tidak bisa mengirim mutasi *Editor*), serta enkripsi HTTPS/WSS.
- **Auto-Reconnect Online:** Jika koneksi internet terputus saat sesi kolaborasi aktif, klien beralih ke antrean lokal sementara (*reconnecting state*) dan otomatis menyinkronkan ulang saat jaringan pulih.
- **Tanpa Eksekusi Kode Arbitrer:** Simulasi dijalankan sepenuhnya di model data aman dalam `sim-core` tanpa menjalankan perintah shell OS pengguna.
