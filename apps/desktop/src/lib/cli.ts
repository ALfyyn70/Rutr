// CLI bergaya RouterOS dan format berkas lab. Fungsi murni, tanpa DOM.
export type Iface = { ip: string; prefix: number };
export type Route = { dst: string; prefix: number; via: string };
export type Device = { id: number; name: string; router: boolean; gateway: string; x: number; y: number; ifaces: Iface[]; switch?: boolean; routes?: Route[]; filters?: { chain: string; src: string; dst: string; action: string }[]; nat?: string[]; subs?: { port: number; vlan: number; ip: string; prefix: number; dhcp?: boolean }[] };
export type Plug = { id: number; port: number };
export type Cable = { a: Plug; b: Plug };

const isIp = (s: unknown) => typeof s === "string" && /^((25[0-5]|2[0-4]\d|1?\d?\d)(\.|$)){4}$/.test(s) && !s.endsWith(".");
function cidr(s = ""): [string, number] | null {
  const [ip, p, rest] = s.split("/");
  return isIp(ip) && /^\d{1,2}$/.test(p ?? "") && +p <= 32 && rest === undefined ? [ip, +p] : null;
}

export const COMMANDS = ["/interface vlan add", "/ip address add", "/ip address print", "/ip address remove", "/ip firewall filter add", "/ip firewall filter print", "/ip firewall filter remove", "/ip firewall nat add", "/ip firewall nat print", "/ip firewall nat remove", "/ip route add", "/ip route print", "/ip route remove", "/system identity set", "/export", "/ping"];

export function complete(line: string): string[] {
  return COMMANDS.filter((c) => c.startsWith(line.startsWith("/") ? line : "/" + line));
}

export function exportRsc(d: Device): string {
  return [
    `/system identity set name=${d.name}`,
    ...d.ifaces.flatMap((i, n) => (i.ip ? [`/ip address add address=${i.ip}/${i.prefix} interface=ether${n + 1}`] : [])),
    ...(d.subs ?? []).flatMap((s) => [`/interface vlan add vlan-id=${s.vlan} interface=ether${s.port + 1}`, ...(s.ip ? [`/ip address add address=${s.ip}/${s.prefix} interface=vlan${s.vlan}`] : [])]),
    ...(d.filters ?? []).map((f) => `/ip firewall filter add chain=${f.chain} action=${f.action}${f.src ? ` src-address=${f.src}` : ""}${f.dst ? ` dst-address=${f.dst}` : ""}`),
    ...(d.nat ?? []).map((n) => `/ip firewall nat add chain=srcnat action=masquerade out-interface=${n}`),
    ...(d.routes ?? []).map((r) => `/ip route add dst-address=${r.dst}/${r.prefix} gateway=${r.via}`),
  ].join("\n");
}

/** Jalankan satu perintah; mengubah `d` langsung. `ping` dikembalikan agar dijalankan pemanggil. */
export function exec(d: Device, line: string): { out: string; ping?: string } {
  const words = line.trim().replace(/^\//, "").split(/\s+/);
  const args: Record<string, string> = {};
  const rest: string[] = [];
  for (const w of words) {
    const eq = w.indexOf("=");
    if (eq > 0) args[w.slice(0, eq)] = w.slice(eq + 1);
    else rest.push(w);
  }
  const cmd = rest.join(" ");
  const fail = (out: string) => ({ out });
  d.routes ??= [];

  if (cmd === "?" || cmd === "help") return { out: COMMANDS.join("\n") };
  if (cmd === "export") return { out: exportRsc(d) };
  if (rest[0] === "ping") return isIp(rest[1]) ? { out: "", ping: rest[1] } : fail("expected address: ping 192.168.1.1");
  if (cmd === "system identity set") {
    if (!/^[\w-]{1,32}$/.test(args.name ?? "")) return fail("invalid value for argument name");
    d.name = args.name;
    return { out: "" };
  }
  if (cmd === "interface vlan add") {
    const vlan = Number(args["vlan-id"]);
    const port = d.ifaces.findIndex((_, k) => `ether${k + 1}` === args.interface);
    if (!Number.isInteger(vlan) || vlan < 1 || vlan > 4094) return fail("invalid value for argument vlan-id");
    if (port < 0) return fail("input does not match any value of interface");
    d.subs ??= [];
    if (d.subs.some((s) => s.vlan === vlan)) return fail(`vlan${vlan} sudah ada`);
    d.subs.push({ port, vlan, ip: "", prefix: 24 });
    return { out: "" };
  }
  if (cmd === "ip address add") {
    const address = cidr(args.address);
    const n = d.ifaces.findIndex((_, k) => `ether${k + 1}` === args.interface);
    if (!address) return fail("invalid value for argument address");
    const sub = d.subs?.find((s) => `vlan${s.vlan}` === args.interface);
    if (sub) {
      Object.assign(sub, { ip: address[0], prefix: address[1] });
      return { out: "" };
    }
    if (n < 0) return fail("input does not match any value of interface");
    if (d.ifaces[n].ip) return fail(`${args.interface} sudah punya alamat, remove dulu`);
    d.ifaces[n] = { ip: address[0], prefix: address[1] };
    return { out: "" };
  }
  const used = d.ifaces.flatMap((i, n) => (i.ip ? [n] : []));
  if (cmd === "ip address print") return { out: ["#  ADDRESS              INTERFACE", ...used.map((n, k) => `${k}  ${`${d.ifaces[n].ip}/${d.ifaces[n].prefix}`.padEnd(20)} ether${n + 1}`)].join("\n") };
  if (rest.slice(0, 3).join(" ") === "ip address remove") {
    const n = /^\d+$/.test(rest[3] ?? "") ? used[+rest[3]] : undefined;
    if (n === undefined) return fail("no such item");
    d.ifaces[n] = { ip: "", prefix: 24 };
    return { out: "" };
  }
  if (rest.slice(0, 2).join(" ") === "ip firewall" && (rest[2] === "filter" || rest[2] === "nat")) {
    d.filters ??= [];
    d.nat ??= [];
    const filters = d.filters;
    const nat = d.nat;
    const list: unknown[] = rest[2] === "filter" ? filters : nat;
    if (rest[3] === "print") {
      const rows = rest[2] === "filter" ? filters.map((f) => `${f.chain} ${f.action} src=${f.src || "any"} dst=${f.dst || "any"}`) : nat.map((n) => `srcnat masquerade out=${n}`);
      return { out: rows.map((r, k) => `${k}  ${r}`).join("\n") };
    }
    if (rest[3] === "remove") {
      if (!/^\d+$/.test(rest[4] ?? "") || +rest[4] >= list.length) return fail("no such item");
      list.splice(+rest[4], 1);
      return { out: "" };
    }
    if (rest[3] !== "add") return fail("expected add, print, atau remove");
    // Argumen yang tidak didukung ditolak, agar aturan tidak diam-diam lebih luas dari yang ditulis.
    const allowed = rest[2] === "filter" ? ["chain", "action", "src-address", "dst-address"] : ["chain", "action", "out-interface"];
    const unknown = Object.keys(args).find((k) => !allowed.includes(k));
    if (unknown) return fail(`argumen belum didukung: ${unknown}`);
    if (rest[2] === "nat") {
      const name = args["out-interface"] ?? "";
      const exists = d.ifaces.some((_, k) => `ether${k + 1}` === name) || d.subs?.some((s) => `vlan${s.vlan}` === name);
      if (args.chain !== "srcnat" || args.action !== "masquerade") return fail("hanya chain=srcnat action=masquerade");
      if (!exists) return fail("input does not match any value of out-interface");
      nat.push(name);
      return { out: "" };
    }
    const src = args["src-address"] ?? "";
    const dst = args["dst-address"] ?? "";
    const valid = (s: string) => !s || isIp(s) || cidr(s) !== null;
    if (!["input", "forward"].includes(args.chain)) return fail("chain harus input atau forward");
    if (!["accept", "drop"].includes(args.action)) return fail("action harus accept atau drop");
    if (!valid(src) || !valid(dst)) return fail("invalid value for address");
    filters.push({ chain: args.chain, src, dst, action: args.action });
    return { out: "" };
  }
  if (cmd === "ip route add") {
    const dst = cidr(args["dst-address"] ?? "0.0.0.0/0");
    if (!dst) return fail("invalid value for argument dst-address");
    if (!isIp(args.gateway)) return fail("invalid value for argument gateway");
    d.routes.push({ dst: dst[0], prefix: dst[1], via: args.gateway });
    return { out: "" };
  }
  if (cmd === "ip route print") return { out: ["#  DST-ADDRESS          GATEWAY", ...d.routes.map((r, k) => `${k}  ${`${r.dst}/${r.prefix}`.padEnd(20)} ${r.via}`)].join("\n") };
  if (rest.slice(0, 3).join(" ") === "ip route remove") {
    if (!/^\d+$/.test(rest[3] ?? "") || +rest[3] >= d.routes.length) return fail("no such item");
    d.routes.splice(+rest[3], 1);
    return { out: "" };
  }
  return fail(`bad command name ${rest[0] ?? ""} (ketik ? untuk daftar perintah)`);
}

/** Validasi berkas .mkt sebelum dipakai: isinya tidak dipercaya. */
export function parseLab(text: string): { devices: Device[]; cables: Cable[]; notes: { x: number; y: number; text: string }[] } {
  const bad = () => new Error("Berkas lab tidak valid.");
  if (text.length > 1_000_000) throw new Error("Berkas terlalu besar (maks 1 MB).");
  const lab = JSON.parse(text);
  if (lab?.version !== 1 || !Array.isArray(lab.devices) || !Array.isArray(lab.cables) || lab.devices.length > 200) throw bad();
  const ports = new Map<number, number>();
  for (const d of lab.devices) {
    const ok = Number.isInteger(d?.id) && !ports.has(d.id) && typeof d.name === "string" && typeof d.router === "boolean" && typeof d.gateway === "string" && Number.isFinite(d.x) && Number.isFinite(d.y)
      && Array.isArray(d.ifaces) && d.ifaces.length > 0 && d.ifaces.length <= 24 && d.ifaces.every((i: Iface) => typeof i?.ip === "string" && Number.isInteger(i.prefix) && i.prefix >= 0 && i.prefix <= 32)
      && (d.routes === undefined || (Array.isArray(d.routes) && d.routes.every((r: Route) => isIp(r?.dst) && isIp(r.via) && Number.isInteger(r.prefix) && r.prefix >= 0 && r.prefix <= 32)));
    if (!ok) throw bad();
    ports.set(d.id, d.ifaces.length);
  }
  const taken = new Set<string>();
  for (const c of lab.cables) {
    for (const p of [c?.a, c?.b]) {
      const key = `${p?.id}:${p?.port}`;
      if (!Number.isInteger(p?.port) || p.port < 0 || p.port >= (ports.get(p.id) ?? 0) || taken.has(key)) throw bad();
      taken.add(key);
    }
  }
  const notes = lab.notes ?? [];
  if (!Array.isArray(notes) || notes.length > 100 || !notes.every((n) => Number.isFinite(n?.x) && Number.isFinite(n.y) && typeof n.text === "string" && n.text.length <= 500)) throw bad();
  return { devices: lab.devices, cables: lab.cables, notes };
}
