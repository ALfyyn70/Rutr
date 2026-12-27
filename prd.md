# Product Requirements Document (PRD) — Rutr

**Versi Dokumen:** 1.0  
**Status:** Draft Awal Siap Eksekusi  
**Platform Utama:** Desktop Offline (Windows & Linux) + Kesiapan Web/PWA dari Satu Basis Kode  
**Bahasa Antarmuka:** Bahasa Indonesia & Bahasa Inggris  

## 1. Ringkasan Eksekutif

Rutr adalah perangkat lunak simulasi jaringan berbasis ekosistem perangkat RouterOS (gaya MikroTik) yang dirancang selengkap **Cisco Packet Tracer**, namun jauh lebih ringan, ramah pemula, dan **Zero-Setup**. Aplikasi mencakup perangkat dan media jaringan dari **PAN hingga WAN/Internet**, menyediakan pengalaman antarmuka mirip **WinBox** sekaligus **CLI**, serta dilengkapi fitur unggulan **Kolaborasi Online ala Canva/Figma melalui tautan berbagi**.

> **Catatan Kepatuhan Merek:** Gunakan nama produk orisinal (Rutr). Hindari penggunaan merek resmi *MikroTik* atau *WinBox* sebagai nama utama produk; nyatakan secara netral sebagai simulator jaringan yang kompatibel dengan sintaks dan alur kerja perangkat RouterOS.

## 2. Latar Belakang & Rumusan Masalah

| Masalah di Ekosistem Saat Ini | Dampak ke Pengguna | Solusi Rutr |
| :--- | :--- | :--- |
| Belum ada simulator khusus perangkat RouterOS selengkap Cisco Packet Tracer | Pemula & siswa kesulitan belajar visualisasi aliran paket | Simulasi murni dengan **Simulation Mode (PDU step-by-step)** & visualisasi *Firewall Packet Flow* |
| GNS3, EVE-NG, dan PNETLab menuntut instalasi rumit (VM, VirtualBox, Npcap, image OS) | Mayoritas pemula berhenti sebelum membuat topologi pertama | **Aturan Zero-Setup:** satu file *portable* (`.exe` / `.AppImage`), nol dependensi tambahan |
| Beban RAM/CPU emulasi VM sangat berat (ratusan MB per router) | Tidak bisa berjalan mulus di PC spek sekolah/laptop standar | **Engine Simulasi Murni (Rust)** yang ringan dan berjalan 100% lokal |
| Kolaborasi mengerjakan topologi/troubleshooting masih manual lewat kirim file berulang | Sulit untuk kelas, mentoring, dan tim teknisi | **Fitur Kolaborasi Online via Link** (real-time, *multi-cursor*, komentar pin, *Shared CLI*) |

## 3. Target Pengguna & Persona

1. **Siswa SMK TKJ / Mahasiswa TI:** Membutuhkan simulator ringan yang bisa dibuka offline di lab sekolah maupun laptop pribadi, dengan skenario praktikum dan tampilan visual yang mudah dipahami.
2. **Guru / Instruktur / Mentor Jaringan:** Membutuhkan mode presentasi (*Follow Presenter*), *Lock Device*, pin komentar di titik kesalahan, dan link *Fork/Template* untuk membagikan soal ujian atau tugas.
3. **Peserta Kursus & Sertifikasi (MTCNA/MTCRE):** Membutuhkan latihan konfigurasi CLI & GUI mirip WinBox, Routing, VLAN, NAT, Firewall, Queue, hingga skenario multi-ISP.
4. **Teknisi Lapangan / RT-RW Net / Admin Jaringan:** Membutuhkan sarana merancang & menguji topologi (FTTH/OLT–ONT, PtP, Load Balance, Hotspot) lalu mengekspor konfigurasi ke file `.rsc`.
5. **Konten Kreator / Komunitas Jaringan:** Membutuhkan tampilan visual animasi paket yang rapi dan *creator-friendly* agar mudah direkam untuk tutorial YouTube, TikTok, dan Reels.

## 4. Visi, Prinsip Produk & Kriteria Anti-Ribet

### 4.1 Aturan Mati: Zero-Setup
Produk **tidak boleh** mengharuskan pengguna memasang atau mengunduh komponen eksternal apa pun untuk mode utama:
- Tanpa Docker, VirtualBox, VMware, atau QEMU.
- Tanpa Npcap, WinTun, Python, Java, atau runtime tambahan.
- Tanpa hak Administrator (Windows) atau `sudo` (Linux).
- Tanpa download file `.iso` atau `.img` terpisah.
- Semua aset (ikon perangkat, font, *template* lab, kamus perintah) tertanam langsung di dalam *bundle* aplikasi.

### 4.2 Perilaku Offline vs. Online
- **Mode Offline (Inti 100% Aktif):** Seluruh simulasi PAN–WAN, editor topologi, antarmuka GUI mirip WinBox, terminal CLI, *Simulation Mode*, ekspor/impor `.rsc`, serta simpan/buka file `.mkt` berjalan penuh tanpa internet.
- **Mode Kolaborasi (Hanya Saat Online):** Fitur berbagi link, *live multi-cursor*, *Shared CLI*, komentar *real-time*, *Follow Presenter*, dan sinkronisasi *cloud* hanya aktif ketika perangkat terhubung ke internet. Saat offline, tombol **[Kolaborasi]** tetap tampil dengan keterangan *“Memerlukan koneksi internet”*.

## 5. Cakupan Perangkat & Media (PAN hingga WAN/Internet)

| Cakupan | Perangkat yang Didukung | Media & Teknologi Link | Protokol / Fitur Inti |
| :--- | :--- | :--- | :--- |
| **PAN** | Smartphone, Smartwatch, Headset, Sensor IoT (suhu/gerak), Gateway IoT/LoRa | Bluetooth, Zigbee, USB, NFC, LoRa | Pairing/Discovery, BLE, MQTT, Serial/USB Tethering |
| **LAN** | PC, Laptop, Printer, CCTV, IP Phone, Unmanaged Switch, Manageable Switch (gaya CSS/CRS), Server Lokal | Copper RJ45 (Cat5e/6), PoE | Ethernet, ARP, DHCP, VLAN (802.1Q), STP/RSTP, DNS, Web/HTTP, RADIUS, NTP, Syslog |
| **WLAN** | Access Point (gaya cAP/hAP), Wireless Controller (gaya CAPsMAN), Klien Wi-Fi | Radio 2.4 GHz / 5 GHz / 6 GHz | 802.11, SSID, WPA2/WPA3, Roaming, Jarak & RSSI (dBm) |
| **MAN** | Router Agregasi, OLT, ODC/ODP (Splitter), ONT/ONU, Antena PtP/PtMP (gaya SXT/LHG), Media Converter | Fiber Optic (SMF/MMF, SFP/SFP+), Radio PtP | OSPF, MPLS/VPLS (tahap lanjut), PPPoE, QinQ, FTTH/GPON (simulasi) |
| **WAN / Internet** | Core Router (gaya CCR), Modem LTE/5G, Cell Tower (eNodeB/gNodeB virtual), Cloud Internet Sandbox, Server Publik tiruan | Fiber Backhaul, Seluler 4G/5G, Coaxial/DSL, Virtual Tunnel | BGP/AS (simulasi), NAT/CGNAT, Root & Public DNS tiruan (`8.8.8.8`, `1.1.1.1`), WireGuard, IPsec, L2TP, OpenVPN |

## 6. Kebutuhan Fungsional Detail

### 6.1 Editor Topologi (Canvas Interaktif)
- **FR-01:** Pengguna dapat menambah, menggeser, menduplikasi, dan menghapus perangkat dengan *drag-and-drop*.
- **FR-02:** Mendukung *zoom*, *pan*, *snap-to-grid*, *multi-select*, *undo/redo*, anotasi teks, dan pengelompokan area (misalnya kotak subnet/VLAN/gedung).
- **FR-03:** Validasi ketat koneksi port dan medium (contoh: kabel Fiber SC/SFP tidak dapat dipasang ke port RJ45 tanpa media converter/SFP).
- **FR-04:** Visualisasi jangkauan nirkabel (*coverage ring* / indikator RSSI) untuk PAN, WLAN, PtP, dan seluler yang berubah secara *real-time* saat perangkat digeser.
- **FR-05:** Mode tampilan rak (*Physical/Rack View*) sebagai pengembangan tahap lanjut.

### 6.2 Engine Simulasi & Visualisasi Paket
- **FR-06:** Simulasi deterministik Layer 1–4 mencakup ARP, DHCP DORA, Routing Table (*Longest Prefix Match*), Bridge/VLAN, dan NAT.
- **FR-07:** Simulasi **Firewall Packet Flow** (`prerouting`, `input`, `forward`, `output`, `postrouting`, `NAT`, `mangle`, `filter`) yang menampilkan secara visual alasan paket diteruskan, diubah, atau di-*drop*.
- **FR-08:** **Simulation Mode (PDU Step-by-Step)** dengan kontrol *Play*, *Pause*, *Forward*, *Back*, dan kecepatan animasi, lengkap dengan panel inspeksi header Ethernet/IP/TCP/UDP.
- **FR-09:** Abstraksi medium (`speed`, `duplex`, `maxDistance`, `attenuation`, `txPower`, `rxSensitivity`, `latency`, `packetLoss`, `PoE`).
- **FR-10:** Node **Cloud Internet Sandbox** bawaan dengan DNS publik tiruan dan web server tiruan agar skenario browsing, NAT, dan *port forwarding* berjalan aman tanpa koneksi internet asli.

### 6.3 Antarmuka Konfigurasi (GUI Mirip WinBox + CLI)
- **FR-11:** Panel *floating window* di dalam canvas yang meniru alur kerja WinBox (Interfaces, Bridge, IP Address, DHCP, DNS, Firewall, Routes, Queues, PPP, Wireless, System, Tools).
- **FR-12:** Terminal CLI RouterOS mendukung *tab completion*, hirarki perintah (`/ip address`, `/ip firewall filter`, `/routing ospf`), bantuan `?`, serta operasi `print/add/set/remove/export`.
- **FR-13:** Perangkat *end-device* (PC/Server/Smartphone) menyediakan pengaturan IP statis/DHCP, `ping`, `traceroute`, `nslookup`, browser HTTP tiruan, dan pemicu IoT dummy (toggle sensor/MQTT).
- **FR-14:** Impor dan ekspor konfigurasi ke file skrip `.rsc`.

### 6.4 Manajemen Proyek Lokal & Template
- **FR-15:** Simpan dan buka proyek dalam format file lokal **`.mkt`** (arsip ZIP berisi topologi, konfigurasi perangkat, skrip `.rsc`, dan metadata komentar).
- **FR-16:** Katalog *template* skenario siap pakai (contoh: *Dasar LAN/DHCP*, *RT/RW Net*, *Hotspot Voucher*, *Failover 2 ISP*, *FTTH OLT–ONT*, *Jaringan Kantor VLAN*, *IoT Smart Home*).
- **FR-17:** Fitur *auto-grading* skenario berbasis pemeriksaan ekspor konfigurasi dan uji konektivitas otomatis.

### 6.5 Fitur Unggulan: Kolaborasi Online (Ala Canva/Figma)
> Seluruh fitur kolaborasi di bagian ini **hanya dapat diakses ketika perangkat online**.

- **FR-18 (Bagikan 1 Klik):** Tombol **[Kolaborasi]** menghasilkan link pendek web dan *deep link* aplikasi (`rutr://join/<code>`) beserta QR Code.
- **FR-19 (Peran & Izin Link):** Mendukung empat jenis akses:
  - **Viewer:** Melihat topologi dan memutar simulasi lokal tanpa mengubah data.
  - **Commenter:** Menambahkan komentar/koreksi pada perangkat atau kabel tanpa mengubah konfigurasi.
  - **Editor:** Mengedit topologi, kabel, dan konfigurasi perangkat secara *real-time*.
  - **Template / Fork:** Membuka link akan membuat salinan proyek pribadi baru.
- **FR-20 (Akses Tamu Tanpa Login):** Peserta baru dapat bergabung cukup dengan nama panggilan sementara; login hanya wajib saat ingin menyimpan proyek secara permanen di *cloud*.
- **FR-21 (Multi-Cursor & Presence):** Menampilkan kursor berwarna + nama tiap kolaborator secara *real-time*, serta *badge* avatar pada perangkat yang sedang dibuka jendela GUI/CLI-nya.
- **FR-22 (Terminal CLI Bersama):** Mendukung mode *Shared CLI* (*pair configuring* dua arah) dan *Read-Only Watch* (siswa menonton mentor mengetik).
- **FR-23 (Mode Follow / Spotlight):** Host/mentor dapat mengaktifkan mode ikuti agar *pan/zoom* dan fokus canvas peserta mengikuti layar mentor.
- **FR-24 (Pin Komentar & Mini-Chat):** Komentar dapat ditempel langsung pada node, kabel, atau baris rule Firewall tertentu dengan status *Open/Resolved* dan fitur *mention* (`@nama`), ditambah panel *chat* ringan di samping.
- **FR-25 (Proteksi Anti-Rusak):**
  - *Lock Device / Area* untuk mengunci perangkat inti (misal `ISP-Cloud` atau `Core-Router`).
  - *Log Aktivitas* yang mencatat siapa mengubah apa dan kapan.
  - *Checkpoint / Riwayat Versi* dengan tombol pemulihan 1 klik.
- **FR-26 (Simpan ke Lokal):** Peserta dapat menekan **Simpan Salinan (`.mkt`)** untuk menyimpan hasil kerja kolaborasi ke komputer dan melanjutkannya secara offline.

## 7. Kebutuhan Non-Fungsional

| Kategori | Target |
| :--- | :--- |
| **Performa & Ringan** | Installer *portable* target ~10–25 MB; penggunaan RAM *idle* rendah agar nyaman di PC spek sekolah (RAM 4 GB) |
| **Responsivitas Canvas** | Animasi paket dan interaksi *drag-and-drop* mulus di 60 FPS pada topologi kecil–menengah |
| **Keandalan Offline** | 0% ketergantungan ke CDN atau internet saat mode simulasi offline digunakan |
| **Keamanan & Isolasi** | Cloud Internet berada di dalam sandbox internal; sesi kolaborasi menggunakan enkripsi TLS/WSS dan token ruang acak |
| **Kompatibilitas OS** | Windows 10/11 (`.exe` *portable*) dan distribusi Linux populer seperti Ubuntu LTS/Fedora/Arch (`.AppImage`) |

## 8. Strategi Pertumbuhan & Potensi Viral

1. **Tampilan Visual *Creator-Friendly*:** Aliran paket dan *Firewall Packet Flow* yang jelas dan menarik untuk direkam di tutorial singkat (TikTok, Reels, YouTube Shorts).
2. **Tautan Tantangan (*Challenge Link*):** Guru/komunitas dapat membagikan lab pemecahan masalah 1 klik (*“Coba perbaiki Load Balance 2 ISP ini”*).
3. **Kesiapan Dual Release:** Satu basis kode dibangun untuk **Desktop Offline** sekaligus siap dikompilasi ke **Web/PWA** sebagai pintu masuk *zero-install* bagi pengguna baru dari media sosial.
4. **Dukungan Bahasa Lokal & Global:** Bahasa Indonesia dan Bahasa Inggris sejak versi awal.
5. **Model Keberlanjutan (Opsional Masa Depan):** Inti simulator tetap gratis untuk mempercepat adopsi; monetisasi potensial melalui fitur manajemen kelas/LMS, modul ujian terverifikasi, atau konektor opsional ke perangkat/CHR eksternal.

## 9. Ruang Lingkup di Luar MVP (*Out of Scope* v1.0)

- *LAN Hosting*, *mDNS auto-discovery*, dan server lokal tertanam untuk kolaborasi offline (ditiadakan agar arsitektur tetap bersih dan bebas kendala firewall OS).
- Bundling VM/emulasi QEMU/MikroTik CHR asli di dalam *installer* utama (bertentangan dengan aturan *Zero-Setup*).
- Emulasi penuh protokol *enterprise* kompleks (MPLS/BGP skala penuh produksi) pada rilis awal.

## 10. Metrik Keberhasilan (KPI)

- Waktu dari *double-click* aplikasi hingga topologi pertama berjalan (*time-to-first-ping*).
- Jumlah file `.mkt` yang dibuat dan dibagikan serta jumlah tautan kolaborasi aktif per minggu.
- Tingkat penyelesaian *template* lab pemula (retensi minggu ke-1 dan ke-4).
- Rasio bug *crash*/gagal koneksi saat bergabung ke ruang kolaborasi online.
