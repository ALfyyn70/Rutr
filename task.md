# Daftar Tugas — Rutr

Acuan: `prd.md`, `tech_stack.md`, `design.md`.
Aturan: satu fase selesai dan teruji dulu, baru lanjut ke fase berikutnya.

## Fase 0 — Fondasi
- [x] `git init` dan buat `.gitignore` (`node_modules/`, `target/`, `dist/`, `.env*`)
- [x] Tambahkan `target/**`, `dist/**`, `.env*` ke `exclude` di `.colabsync/config.json`
- [x] Buat monorepo: `apps/desktop` (Tauri v2 + Svelte 5 + TS), `crates/sim-core`
- [x] Aplikasi kosong bisa dibuka lewat `tauri dev`
- [ ] Uji build `.exe` di Windows 10 tanpa WebView2, tentukan cara penanganannya

**Selesai jika:** jendela kosong terbuka dan `cargo test` berjalan.

## Fase 1 — Engine `ping` (tanpa UI)
Topologi uji: PC1 — Router — PC2 (dua subnet).
- [x] Model data: node, port, link, IP/prefix, gateway
- [x] Antrean event deterministik (dasar untuk step-by-step)
- [x] ARP request/reply dan ARP cache
- [x] Forwarding router: connected route, longest prefix match, TTL
- [x] ICMP echo request/reply
- [x] Error jelas: gateway salah, port down, tidak ada route

**Selesai jika:** `cargo test` membuktikan PC1 bisa ping PC2, dan gagal dengan alasan yang benar saat konfigurasi salah.

## Fase 2 — MVP di layar
- [ ] Canvas Konva: tambah, geser, hapus PC dan Router
- [ ] Tarik kabel antar port, tolak port yang sudah terpakai
- [ ] Panel properti untuk IP, prefix, gateway
- [ ] Command Tauri untuk memanggil `sim-core`
- [ ] Tombol `ping` dengan hasil teks
- [ ] Animasi paket sederhana mengikuti event engine

**Selesai jika:** pengguna baru bisa membuat topologi dan ping berhasil tanpa membaca panduan.

## Fase 3 — Simpan dan CLI
- [x] Simpan/buka `.mkt` (JSON, belum ZIP), validasi skema, batas ukuran
- [x] Terminal (input biasa, belum xterm.js)
- [x] Perintah awal: `/ip address add|print|remove`, `/ip route add|print`, `ping`
- [x] Tab completion dan bantuan `?`
- [ ] Ekspor/impor `.rsc` (ekspor sudah, impor belum)

## Fase 4 — LAN
- [x] Switch dan bridge (MAC table)
- [x] DHCP server dan client
- [x] VLAN 802.1Q (access/trunk di switch)
- [ ] Mode Simulation: play, pause, step maju/mundur, inspeksi header

## Fase 5 — NAT dan Firewall
- [ ] Filter, NAT masquerade, port forwarding (filter dan masquerade selesai, port forwarding belum)
- [ ] Visualisasi Firewall Packet Flow
- [ ] Cloud Internet Sandbox dengan DNS tiruan

## Fase 6 — Kolaborasi (online)
- [ ] Relay WebSocket dan room dengan token acak
- [ ] CRDT: dokumen komentar terpisah dari topologi/konfigurasi
- [ ] Izin Viewer/Commenter/Editor ditegakkan di server
- [ ] Multi-cursor, pin komentar, Follow

## Nanti (setelah v1 stabil)
Wireless dan RSSI, FTTH/GPON, OSPF, VPN, PAN/IoT, template lab, auto-grading, Web/PWA.
