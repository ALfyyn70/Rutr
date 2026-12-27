<script lang="ts">
  import { getVersion } from "@tauri-apps/api/app";
  import { invoke } from "@tauri-apps/api/core";
  import DeviceWindow from "$lib/DeviceWindow.svelte";
  import Terminal from "$lib/Terminal.svelte";
  import { parseLab, type Route } from "$lib/cli";

  type Iface = { ip: string; prefix: number };
  type Device = { id: number; name: string; router: boolean; gateway: string; x: number; y: number; ifaces: Iface[]; routes?: Route[]; switch?: boolean; vlans?: number[]; dhcp?: number[]; subs?: Sub[]; filters?: { chain: string; src: string; dst: string; action: string }[]; nat?: string[] };
  type Sub = { port: number; vlan: number; ip: string; prefix: number; dhcp?: boolean };
  type Plug = { id: number; port: number };
  type Cable = { a: Plug; b: Plug };
  type Hop = { from: number; to: number; label: string };
  type Row = { from: string; to: string; type: string };

  const iface = (ip = ""): Iface => ({ ip, prefix: 24 });
  const ports = (...ips: string[]) => Array.from({ length: 5 }, (_, n) => iface(ips[n]));

  let devices = $state<Device[]>([]);
  let cables = $state<Cable[]>([]);
  let nextId = 1;
  let width = $state(0);
  let height = $state(0);
  let version = $state("");

  let selected = $state<number | null>(null);
  let cableSel = $state<Cable | null>(null);
  let pending = $state<Plug | null>(null);
  let target = $state("");
  let status = $state<{ ok: boolean; message: string } | null>(null);
  let dot = $state<{ x: number; y: number; label: string } | null>(null);
  let events = $state<Row[]>([]);
  let simulation = $state(false);
  let zoom = $state(1);
  let dark = $state(true);
  let drag: { id: number; dx: number; dy: number } | null = null;
  let run = 0;
  let wiring = $state(false);
  let menu = $state<number | null>(null);
  let cat = $state<"net" | "end">("net");
  let speed = $state(5);
  let scenarios = $state<{ ok: boolean; src: string; dst: string }[]>([]);
  // Lampu port: 42px dari pusat perangkat, di sepanjang kabel.
  const lamp = (a: Plug, b: Plug) => {
    const p = byId(a.id), q = byId(b.id);
    const t = Math.min(0.4, 42 / (Math.hypot(q.x - p.x, q.y - p.y) || 1));
    return { x: p.x + (q.x - p.x) * t, y: p.y + (q.y - p.y) * t };
  };
  let svg: SVGSVGElement;

  $effect(() => {
    document.documentElement.dataset.theme = dark ? "dark" : "light";
  });

  const current = $derived(devices.find((d) => d.id === selected));
  const byId = (id: number) => devices.find((d) => d.id === id)!;
  const portPos = (p: Plug) => {
    const d = byId(p.id);
    return { x: d.x + (p.port - (d.ifaces.length - 1) / 2) * 12, y: d.y - 22 };
  };
  const used = (p: Plug) => cables.some((c) => [c.a, c.b].some((e) => e.id === p.id && e.port === p.port));

  let step = $state(-1);

  let filters = $state({ ARP: true, ICMP: true, DHCP: true });
  const shown = $derived(events.filter((e) => filters[e.type.split(" ")[0] as keyof typeof filters]));
  let playing = $state(false);

  $effect(() => {
    if (!playing) return;
    const timer = setInterval(() => {
      if (step >= shown.length - 1) playing = false;
      else show(step + 1);
    }, 2500 / speed);
    return () => clearInterval(timer);
  });

  function play() {
    if (!playing && step >= shown.length - 1) step = -1;
    playing = !playing;
  }

  // Step maju/mundur di Event List; menghentikan animasi yang sedang berjalan.
  function show(n: number) {
    run++;
    step = Math.max(0, Math.min(shown.length - 1, n));
    const e = shown[step];
    const a = devices.find((d) => d.name === e?.from);
    const b = devices.find((d) => d.name === e?.to);
    dot = a && b ? { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2, label: e.type } : null;
  }

  function stop() {
    step = -1;
    playing = false;
    run++;
    dot = null;
    status = null;
    events = [];
  }

  function clearAll() {
    stop();
    devices = [];
    cables = [];
    notes = [];
    selected = null;
    cableSel = null;
    pending = null;
  }

  function add(router: boolean) {
    stop();
    const prefix = router ? "R" : "PC";
    let n = 1;
    while (devices.some((d) => d.name === prefix + n)) n++;
    devices.push({
      id: nextId, name: prefix + n, router, gateway: "",
      x: 80 + (devices.length % 5) * 100, y: 70 + (devices.length % 4) * 90,
      ifaces: router ? ports() : [iface()],
    });
    selected = nextId++;
  }

  // Prefix bawaan mengikuti kelas IP (A /8, B /16, C /24) selama belum diubah.
  function classful(i: { ip: string; prefix: number }) {
    const first = parseInt(i.ip, 10);
    if (i.prefix === 24 && first > 0 && first < 192) i.prefix = first < 128 ? 8 : 16;
  }

  function addSwitch() {
    add(false);
    const d = devices[devices.length - 1];
    let n = 1;
    while (devices.some((x) => x.name === "SW" + n)) n++;
    Object.assign(d, { name: "SW" + n, switch: true, vlans: [1, 1, 1, 1, 1], ifaces: ports() });
  }

  function remove() {
    stop();
    pending = null;
    if (cableSel) {
      cables = cables.filter((c) => c !== cableSel);
      cableSel = null;
    } else if (selected !== null) {
      cables = cables.filter((c) => c.a.id !== selected && c.b.id !== selected);
      devices = devices.filter((d) => d.id !== selected);
      selected = null;
    }
  }

  function plug(p: Plug) {
    stop();
    if (used(p)) {
      status = { ok: false, message: "Port sudah terpakai." };
      pending = null;
    } else if (!pending) {
      pending = p;
    } else {
      if (pending.id !== p.id) cables.push({ a: pending, b: p });
      pending = null;
    }
  }

  function point(e: PointerEvent) {
    return new DOMPoint(e.clientX, e.clientY).matrixTransform(svg.getScreenCTM()!.inverse());
  }

  function grab(e: PointerEvent, d: Device) {
    cableSel = null;
    if (wiring) {
      menu = d.id;
      return;
    }
    selected = d.id;
    const p = point(e);
    drag = { id: d.id, dx: p.x - d.x, dy: p.y - d.y };
  }

  function move(e: PointerEvent) {
    if (!drag) return;
    const p = point(e);
    const d = byId(drag.id);
    d.x = Math.min(width / zoom - 32, Math.max(32, p.x - drag.dx));
    d.y = Math.min(height / zoom - 55, Math.max(25, p.y - drag.dy));
  }

  function keys(e: KeyboardEvent) {
    if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) return;
    if (e.ctrlKey && (e.key === "z" || e.key === "y")) {
      e.preventDefault();
      travel(e.key === "z" ? -1 : 1);
    }
    if (e.key === "Delete") remove();
    if (e.key === "Escape") {
      pending = null;
      menu = null;
      wiring = false;
    }
    const step: Record<string, [number, number]> = { ArrowLeft: [-10, 0], ArrowRight: [10, 0], ArrowUp: [0, -10], ArrowDown: [0, 10] };
    if (current && step[e.key]) {
      e.preventDefault();
      current.x += step[e.key][0];
      current.y += step[e.key][1];
    }
  }

  const activate = (e: KeyboardEvent, action: () => void) => {
    if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      action();
    }
  };

  let term = $state<number | null>(null);
  const termDevice = $derived(devices.find((d) => d.id === term));

  async function terminalPing(ip: string) {
    selected = term;
    target = ip;
    await ping();
    return status?.message ?? "dibatalkan";
  }

  function save() {
    const link = document.createElement("a");
    link.href = URL.createObjectURL(new Blob([JSON.stringify({ version: 1, devices, cables, notes }, null, 2)]));
    link.download = "lab.mkt";
    link.click();
    URL.revokeObjectURL(link.href);
  }

  async function open(input: HTMLInputElement) {
    const file = input.files?.[0];
    input.value = "";
    if (!file) return;
    try {
      const lab = parseLab(await file.text());
      clearAll();
      term = null;
      devices = lab.devices;
      cables = lab.cables;
      notes = lab.notes;
      nextId = Math.max(0, ...devices.map((d) => d.id)) + 1;
    } catch (error) {
      status = { ok: false, message: error instanceof Error ? error.message : String(error) };
    }
  }

  let win = $state<number | null>(null);
  const winDevice = $derived(devices.find((d) => d.id === win));
  let ctx = $state<{ id: number; x: number; y: number } | null>(null);
  let about: HTMLDialogElement;
  let fileInput: HTMLInputElement;

  const peersOf = (id: number, count: number) =>
    Array.from({ length: count }, (_, port) => {
      for (const c of cables) {
        for (const [a, b] of [[c.a, c.b], [c.b, c.a]]) {
          if (a.id === id && a.port === port) return `${byId(b.id).name} ether${b.port + 1}`;
        }
      }
      return "";
    });

  function context(e: MouseEvent, id: number) {
    e.preventDefault();
    selected = id;
    ctx = { id, x: e.clientX, y: e.clientY };
  }

  const menus: [string, [string, () => void][]][] = [
    ["File", [["New", clearAll], ["Open…", () => fileInput.click()], ["Save", save]]],
    ["Edit", [["Undo", () => travel(-1)], ["Redo", () => travel(1)], ["Delete", remove]]],
    ["View", [["Zoom In", () => (zoom = Math.min(2, zoom + 0.25))], ["Zoom Out", () => (zoom = Math.max(0.5, zoom - 0.25))], ["Fit to View", () => (zoom = 1)], ["Dark / Light", () => (dark = !dark)]]],
    ["Tools", [["Reset Simulation", () => stop()]]],
    ["Help", [["About", async () => { version = await getVersion(); about.showModal(); }]]],
  ];

  type Note = { x: number; y: number; text: string };
  let notes = $state<Note[]>([]);
  let noting = $state(false);

  // Riwayat berupa snapshot; menangkap semua perubahan, termasuk dari Terminal dan WinBox.
  let past = $state<string[]>([JSON.stringify({ devices: [], cables: [], notes: [] })]);
  let at = $state(0);
  const snapshot = () => JSON.stringify({ devices, cables, notes });

  function commit(state = snapshot()) {
    if (state === past[at]) return;
    past = [...past.slice(Math.max(0, at - 99), at + 1), state];
    at = past.length - 1;
  }

  // Jeda 400 ms supaya satu kali ketik atau geser tidak jadi puluhan langkah.
  $effect(() => {
    const state = snapshot();
    const timer = setTimeout(() => commit(state), 400);
    return () => clearTimeout(timer);
  });

  function travel(step: number) {
    commit();
    const next = at + step;
    if (next < 0 || next >= past.length) return;
    stop();
    at = next;
    ({ devices, cables, notes } = JSON.parse(past[next]));
    nextId = Math.max(nextId, ...devices.map((d) => d.id + 1));
    selected = null;
    cableSel = null;
    pending = null;
    menu = null;
  }

  function place(e: MouseEvent) {
    if (!noting) return;
    const p = new DOMPoint(e.clientX, e.clientY).matrixTransform(svg.getScreenCTM()!.inverse());
    notes.push({ x: p.x, y: p.y, text: "" });
    noting = false;
  }

  async function ping(dhcp = false) {
    stop();
    if (!current) return;
    const mine = run;
    const source = current.name;
    const ids = devices.map((d) => d.id);
    const index = (p: Plug) => [ids.indexOf(p.id), p.port];
    try {
      const out = await invoke<{ ok: boolean; message: string; hops: Hop[]; lease: [string, number, string] | null }>("ping", {
        nodes: devices.map((d) => ({ name: d.name, router: d.router, gateway: d.router ? "" : d.gateway, ifaces: d.ifaces, switch: !!d.switch, vlans: d.vlans ?? [], filters: (d.filters ?? []).map((f) => [f.chain === "forward", f.src, f.dst, f.action === "drop"]), masq: (d.nat ?? []).map((name) => { const k = (d.subs ?? []).findIndex((s) => "vlan" + s.vlan === name); return k >= 0 ? d.ifaces.length + k : d.ifaces.findIndex((_, n) => "ether" + (n + 1) === name); }).filter((n) => n >= 0), dhcp: [...(d.dhcp ?? []), ...(d.subs ?? []).flatMap((s, k) => (s.dhcp ? [d.ifaces.length + k] : []))], subs: (d.subs ?? []).map((s) => [s.port, s.vlan, s.ip, s.prefix]), routes: (d.routes ?? []).map((r) => [r.dst, r.prefix, r.via]) })),
        links: cables.map((c) => [index(c.a), index(c.b)]),
        from: ids.indexOf(current.id),
        to: dhcp ? "dhcp" : target,
      });
      for (const hop of out.hops) {
        if (run !== mine) return;
        const a = byId(ids[hop.from]);
        const b = byId(ids[hop.to]);
        events.push({ from: a.name, to: b.name, type: hop.label });
        for (let i = 0; i <= 20; i++) {
          if (run !== mine) return;
          dot = { x: a.x + ((b.x - a.x) * i) / 20, y: a.y + ((b.y - a.y) * i) / 20, label: hop.label };
          await new Promise((r) => setTimeout(r, 100 / speed));
        }
      }
      if (run !== mine) return;
      dot = null;
      status = out;
      if (out.lease) {
        const d = byId(ids[ids.indexOf(current!.id)]);
        d.ifaces[0] = { ip: out.lease[0], prefix: out.lease[1] };
        d.gateway = out.lease[2];
        return;
      }
      scenarios.push({ ok: out.ok, src: source, dst: target });
    } catch (error) {
      status = { ok: false, message: String(error) };
    }
  }
</script>

<svelte:window onkeydown={keys} onpointerup={() => (drag = null)} onclick={() => (ctx = null)} />

<main>
  <nav class="bar menu">
    <strong>Rutr</strong>
    {#each menus as [title, items]}
      <details name="menu">
        <summary>{title}</summary>
        <div class="drop">{#each items as [label, action]}<button onclick={(e) => { e.currentTarget.closest("details")!.open = false; action(); }}>{label}</button>{/each}</div>
      </details>
    {/each}
  </nav>
  <div class="bar">
    <button onclick={clearAll}>New</button><label><input type="file" accept=".mkt" onchange={(e) => open(e.currentTarget)} hidden />Open…</label><button onclick={save}>Save</button><i></i>
    <button onclick={() => travel(-1)}>Undo</button><button onclick={() => travel(1)} disabled={at >= past.length - 1}>Redo</button><i></i>
    <button onclick={() => (zoom = Math.max(0.5, zoom - 0.25))}>Zoom −</button>
    <button onclick={() => (zoom = 1)}>{zoom * 100}%</button>
    <button onclick={() => (zoom = Math.min(2, zoom + 0.25))}>Zoom +</button><i></i>
    <button disabled>Lab</button><button onclick={save} disabled={!devices.length}>Export JSON</button>
    <label class="end"><input type="checkbox" bind:checked={dark} /> Dark mode</label>
  </div>
  <div class="bar tabs">
    <button class="on">Logical</button><button disabled>Physical</button><span>[Root]</span>
    <button class={["end", !simulation && "on"]} onclick={() => (simulation = false)}>Realtime</button>
    <button class={[simulation && "on"]} onclick={() => (simulation = true)}>Simulation</button>
  </div>

  <div class="work">
    <div class="stage" bind:clientWidth={width} bind:clientHeight={height}>
      <svg bind:this={svg} viewBox="0 0 {(width || 1) / zoom} {(height || 1) / zoom}" onpointermove={move} onclick={place} onkeydown={(e) => e.key === "Escape" && (noting = false)} role="application" aria-label="Topologi jaringan">
        {#each cables as c}
          {#each [[c.a, c.b]] as [a, b]}
            <line class={["cable", cableSel === c && "on"]} x1={byId(a.id).x} y1={byId(a.id).y} x2={byId(b.id).x} y2={byId(b.id).y}
              role="button" tabindex="0" aria-label="Kabel {byId(a.id).name} ke {byId(b.id).name}"
              onclick={() => { cableSel = c; selected = null; }}
              onkeydown={(e) => activate(e, () => { cableSel = c; selected = null; })} />
          {/each}
        {/each}
        {#each devices as d (d.id)}
          <g class={["device", d.router ? "router" : "pc", selected === d.id && "on"]} role="button" tabindex="0" aria-label={d.name}
            onpointerdown={(e) => e.button === 0 && grab(e, d)}
            ondblclick={() => !wiring && (win = d.id)}
            oncontextmenu={(e) => context(e, d.id)}
            onkeydown={(e) => activate(e, () => (wiring ? (menu = d.id) : (selected = d.id)))}>
            <rect x={d.x - 31} y={d.y - 21} width="62" height="42" rx="4" />
            <text class="model" x={d.x} y={d.y + 4}>{d.router ? "hEX" : d.switch ? "CRS" : "PC"}</text>
            <text x={d.x} y={d.y + 39}>{d.name}</text>
            <text class="sub" x={d.x} y={d.y + 52}>{d.router ? "hEX" : "PC"}</text>
          </g>
        {/each}
        {#each cables as c}
          <circle class="lamp" cx={lamp(c.a, c.b).x} cy={lamp(c.a, c.b).y} r="4"><title>ether{c.a.port + 1}</title></circle>
          <circle class="lamp" cx={lamp(c.b, c.a).x} cy={lamp(c.b, c.a).y} r="4"><title>ether{c.b.port + 1}</title></circle>
        {/each}
        {#each notes as note, k}
          <foreignObject x={note.x} y={note.y} width="210" height="76">
            <div class="note">
              <button aria-label="Hapus catatan" onclick={() => notes.splice(k, 1)}>✕</button>
              <textarea aria-label="Catatan" placeholder="Tulis catatan…" maxlength="500" bind:value={note.text}></textarea>
            </div>
          </foreignObject>
        {/each}
        {#if dot}
          <rect class="packet" x={dot.x - 11} y={dot.y - 7} width="22" height="14" />
          <path class="flap" d="M{dot.x - 11} {dot.y - 7}l11 8l11 -8" />
        {/if}
      </svg>

      {#if !devices.length}
        <div class="empty"><b>Topologi kosong</b><p>Klik tile di palet bawah untuk menaruh perangkat.<br />Hubungkan lewat kategori Connections.</p></div>
      {/if}
      {#if menu !== null && wiring}
        <section class="window">
          <h2>{byId(menu).name} — pilih port</h2>
          {#each byId(menu).ifaces as _, port}
            {@const busy = used({ id: menu, port })}
            <button class="port" disabled={busy} onclick={() => { plug({ id: menu!, port }); menu = null; }}>
              <span>ether{port + 1}</span><span class={busy ? "fail" : "ok"}>{busy ? "✕ dipakai" : "● bebas"}</span>
            </button>
          {/each}
        </section>
      {:else if current && !wiring}
        <section class="window">
          <h2>{current.router ? "Router Config" : "Host Config"} — {current.name}<button class="flat" aria-label="Tutup" onclick={() => (selected = null)}>✕</button></h2>
          <button onclick={() => (win = current!.id)}>Open</button>
          <label class="row">Nama <input bind:value={current.name} oninput={stop} /></label>
          {#each current.ifaces as i, port}
            <div class="row"><span>ether{port + 1}</span>
              {#if current.switch}
                <input aria-label="VLAN ether{port + 1}, 0 untuk trunk" title="0 = trunk" type="number" min="0" max="4094" bind:value={() => current!.vlans![port], (v) => (current!.vlans![port] = v ?? 1)} oninput={stop} />
              {:else}
              <span class="ipbox">
                <input aria-label="IP ether{port + 1}" bind:value={i.ip} oninput={stop} onchange={() => classful(i)} />/<input aria-label="Prefix ether{port + 1}" type="number" min="0" max="32" bind:value={() => i.prefix, (v) => (i.prefix = v ?? 24)} oninput={stop} />
              </span>
              {/if}
            </div>
            {#if current.router}
              <label><input type="checkbox" checked={current.dhcp?.includes(port)} onchange={(e) => (current!.dhcp = e.currentTarget.checked ? [...(current!.dhcp ?? []), port] : (current!.dhcp ?? []).filter((p) => p !== port))} /> DHCP server ether{port + 1}</label>
            {/if}
          {/each}
          {#if current.router}
            {#each current.subs ?? [] as s, k}
              <div class="ipbox">
                vlan<input aria-label="VLAN ID" type="number" min="1" max="4094" bind:value={s.vlan} oninput={stop} />
                <select aria-label="Port induk" bind:value={s.port} onchange={stop}>{#each current.ifaces as _, p}<option value={p}>ether{p + 1}</option>{/each}</select>
                <label><input type="checkbox" bind:checked={s.dhcp} />DHCP</label>
                <button aria-label="Hapus interface VLAN" onclick={() => { current!.subs!.splice(k, 1); stop(); }}>✕</button>
              </div>
              <div class="ipbox"><input aria-label="IP vlan{s.vlan}" bind:value={s.ip} oninput={stop} onchange={() => classful(s)} />/<input aria-label="Prefix vlan{s.vlan}" type="number" min="0" max="32" bind:value={s.prefix} oninput={stop} /></div>
            {/each}
            <button onclick={() => (current!.subs = [...(current!.subs ?? []), { port: 0, vlan: 10, ip: "", prefix: 24 }])}>Tambah interface VLAN</button>
          {/if}
          {#if !current.router}<label class="row">Gateway <input bind:value={current.gateway} oninput={stop} /></label>{/if}
          <label class="row">Ping ke <input bind:value={target} /></label>
          <button class="on" onclick={() => ping()}>Ping</button>
          {#if !current.router && !current.switch}<button onclick={() => ping(true)}>Minta IP (DHCP)</button>{/if}
          {#if current.router}<button onclick={() => (term = current!.id)}>Terminal</button>{/if}
        </section>
      {/if}
      {#if winDevice}
        {#key winDevice.id}<DeviceWindow device={winDevice} peers={peersOf(winDevice.id, winDevice.ifaces.length)} onchange={stop} onterminal={() => { term = winDevice!.id; win = null; }} onclose={() => (win = null)} />{/key}
      {/if}
      {#if termDevice}
        {#key termDevice.id}<Terminal device={termDevice} onping={terminalPing} onchange={stop} onclose={() => (term = null)} />{/key}
      {/if}
    </div>

    {#if simulation}
      <aside class="sim">
        <div class="head"><h3>Simulation Panel</h3><button onclick={stop}>Clear</button></div>
        <div class="head"><span>Event List</span><details class="filters">
          <summary>Filters ▾</summary>
          <div class="drop">{#each ["ARP", "ICMP", "DHCP"] as const as type}<label><input type="checkbox" bind:checked={filters[type]} onchange={() => { step = -1; playing = false; dot = null; }} /> {type}</label>{/each}</div>
        </details></div>
        <div class="sheet grow">
          <table>
            <thead><tr><th>Vis</th><th>#</th><th>Last Device</th><th>At Device</th><th>Type</th></tr></thead>
            <tbody>
              {#each shown as e, n}
                <tr class={[step === n && "cur"]}><td class={status && !status.ok && e === events[events.length - 1] ? "fail" : "ok"}>{status && !status.ok && e === events[events.length - 1] ? "✕" : "✓"}</td><td>{n + 1}</td><td>{e.from}</td><td>{e.to}</td><td>{e.type.split(" ")[0]}</td></tr>
              {/each}
            </tbody>
          </table>
        </div>
        <div class="head"><button onclick={() => { playing = false; show(step < 0 ? shown.length - 1 : step - 1); }} disabled={!shown.length || step === 0}>◀ Back</button><button onclick={() => { playing = false; show(step + 1); }} disabled={!shown.length || step === shown.length - 1}>Forward ▶</button></div>
        <button class={[playing && "on"]} onclick={play} disabled={!shown.length}>{playing ? "Pause" : "Auto Capture / Play"}</button>
        <button onclick={stop}>Reset Simulation</button>
        <label>Play Speed <input type="range" min="1" max="10" bind:value={speed} /></label>
      </aside>
    {/if}

    <aside class="tools">
      <span>Common Tools</span>
      <button class={[!wiring && "on"]} onclick={() => { wiring = false; menu = null; pending = null; }}>Select</button>
      <button disabled>Move Layout</button><button class={[noting && "on"]} onclick={() => (noting = !noting)}>Place Note</button>
      <button onclick={remove} disabled={!current && !cableSel}>Delete</button>
      <button onclick={() => (win = selected)} disabled={!current}>Inspect</button><button disabled>Draw</button><button disabled>Resize</button>
      <button onclick={() => ping()} disabled={!current}>Add Simple PDU</button>
      <button disabled>Add Complex PDU</button>
    </aside>
  </div>

  <div class="palette">
    <div class="cats">
      <button class={[cat === "net" && !wiring && "on"]} onclick={() => { cat = "net"; wiring = false; }}>Network Devices</button>
      <button class={[cat === "end" && !wiring && "on"]} onclick={() => { cat = "end"; wiring = false; }}>End Devices</button>
      <button disabled>Components</button>
      <button class={[wiring && "on"]} onclick={() => { wiring = true; menu = null; selected = null; }}>Connections</button>
      <button disabled>Misc</button><button disabled>Multiuser</button>
    </div>
    <div class="subs"><span class="on">{wiring ? "Kabel" : cat === "net" ? "Routers" : "Hosts"}</span></div>
    <div class="tiles">
      {#if wiring}
        <button class="tile on"><b>Ethernet</b><small>lurus</small></button>
      {:else}
        <button class="tile" onclick={() => add(cat === "net")}><b>{cat === "net" ? "hEX" : "PC"}</b><small>{cat === "net" ? "RB750Gr3" : "Host"}</small></button>
      {/if}
      {#if cat === "net" && !wiring}<button class="tile" onclick={addSwitch}><b>CRS</b><small>Switch</small></button>{/if}
      <p>{wiring ? "Klik perangkat, pilih port, lalu klik perangkat tujuan. Esc batal." : "Klik tile untuk menaruh perangkat."}</p>
    </div>
    <div class="scen">
      <div class="head"><h3>Scenario 0</h3><button onclick={() => (scenarios = [])}>Delete</button></div>
      <div class="sheet grow">
        <table>
          <thead><tr><th>Fire</th><th>Last Status</th><th>Source</th><th>Destination</th><th>Type</th></tr></thead>
          <tbody>
            {#each scenarios as s}
              <tr><td class={s.ok ? "ok" : "fail"}>●</td><td class={s.ok ? "ok" : "fail"}>{s.ok ? "Successful" : "Failed"}</td><td>{s.src}</td><td>{s.dst}</td><td>ICMP</td></tr>
            {:else}
              <tr><td colspan="5">Belum ada PDU</td></tr>
            {/each}
          </tbody>
        </table>
      </div>
    </div>
  </div>

  <footer>
    <span role="status" class={status ? (status.ok ? "ok" : "fail") : ""}>{status?.message ?? `Siap — ${devices.length} perangkat, ${cables.length} link`}</span>
    <span>{simulation ? "Simulation" : "Realtime"} · {zoom * 100}%</span>
  </footer>
</main>

<input bind:this={fileInput} type="file" accept=".mkt" hidden onchange={(e) => open(e.currentTarget)} />

{#if ctx}
  <div class="drop ctx" style:left="{ctx.x}px" style:top="{ctx.y}px">
    <button onclick={() => (win = ctx!.id)}>Open</button>
    <button onclick={() => (selected = ctx!.id)}>Rename / Konfigurasi</button>
    <button class="fail" onclick={remove}>Delete</button>
  </div>
{/if}

<dialog bind:this={about}>
  <h3>Rutr</h3>
  <p>Simulator jaringan bergaya RouterOS. Versi {version}</p>
  <form method="dialog"><button class="on">Close</button></form>
</dialog>

<style>
  :global(:root) { color-scheme: dark; --canvas: #1c2027; --surface: #21262e; --btn: #2b323c; --border: #3a4350; --grid: #282e37; --text: #e6e9ee; --muted: #8b95a5; --accent: #3f7fc0; --soft: #315c8a; --up: #56b37f; --down: #e27a7a; }
  :global(:root[data-theme="light"]) { color-scheme: light; --canvas: #fff; --surface: #dfe3e8; --btn: #e3e7ec; --border: #9aa5b4; --grid: #e3e7ee; --text: #1b222c; --muted: #5d6877; --accent: #2f6eb2; --soft: #b8d2ea; --up: #2e7d52; --down: #b23a3a; }
  :global(body) { margin: 0; overflow: hidden; background: var(--surface); color: var(--text); font: 12px Inter, system-ui, sans-serif; }
  main { display: flex; flex-direction: column; height: 100vh; }
  .bar { display: flex; align-items: center; gap: 8px; height: 32px; padding: 0 10px; border-bottom: 1px solid var(--border); flex: none; }
  .menu { height: 23px; gap: 18px; }
  .menu strong { color: var(--accent); }
  .tabs { height: 25px; gap: 0; padding: 0 8px; }
  .tabs button { height: 25px; padding: 0 12px; border-radius: 0; }
  .tabs span { margin-left: 12px; color: var(--muted); }
  i { width: 1px; height: 20px; background: var(--border); }
  .bar label:has([type="file"]) { padding: 3px 9px; background: var(--btn); border: 1px solid var(--border); border-radius: 3px; cursor: pointer; }
  .cur { background: var(--soft); }
  summary { list-style: none; cursor: pointer; }
  details { position: relative; }
  .drop { display: flex; flex-direction: column; min-width: 160px; padding: 3px; background: var(--surface); border: 1px solid var(--border); border-radius: 4px; }
  details .drop { position: absolute; top: 20px; left: 0; z-index: 20; }
  .drop button { border: 0; text-align: left; background: none; }
  .drop button:hover { background: var(--accent); color: #fff; }
  .ctx { position: fixed; z-index: 20; }
  dialog { background: var(--surface); color: var(--text); border: 2px solid var(--accent); border-radius: 5px; }
  .empty { position: absolute; inset: 40% 0 auto; text-align: center; pointer-events: none; z-index: 1; }
  .note { display: flex; flex-direction: column; height: 100%; box-sizing: border-box; background: #fff1a8; border: 1px solid #b9a94f; border-radius: 3px; }
  .note button { align-self: flex-end; height: 16px; padding: 0 4px; border: 0; background: none; color: #222; }
  .note textarea { flex: 1; resize: none; border: 0; background: none; color: #222; font: 12px Inter, system-ui, sans-serif; }
  details.filters .drop { left: auto; right: 0; padding: 6px 10px; min-width: 100px; }
  .end { margin-left: auto; }
  button { height: 23px; padding: 0 9px; font: inherit; color: var(--text); background: var(--btn); border: 1px solid var(--border); border-radius: 3px; cursor: pointer; white-space: nowrap; }
  button:disabled { opacity: 0.45; cursor: default; }
  button.on { background: var(--soft); border-color: var(--accent); }
  .flat { border: 0; background: none; }
  .work { flex: 1; display: flex; min-height: 0; }
  .stage { flex: 1; position: relative; min-width: 0; background: var(--canvas); }
  svg { position: absolute; width: 100%; height: 100%; touch-action: none; user-select: none; background: linear-gradient(var(--grid) 1px, transparent 1px) 0 0 / 32px 32px, linear-gradient(90deg, var(--grid) 1px, transparent 1px) 0 0 / 32px 32px; }
  .window { position: absolute; top: 8px; right: 8px; width: 260px; max-height: calc(100% - 16px); box-sizing: border-box; overflow: auto; display: flex; flex-direction: column; gap: 6px; padding: 0 8px 8px; background: var(--surface); border: 2px solid var(--accent); border-radius: 5px; }
  h2 { display: flex; justify-content: space-between; align-items: center; min-height: 24px; margin: 0 -8px; padding: 0 8px; font-size: 12px; border-bottom: 1px solid var(--border); }
  h3 { margin: 0; font-size: 12px; color: var(--accent); }
  .port, .head { display: flex; justify-content: space-between; align-items: center; gap: 6px; }
  .port { flex: none; }
  .row { display: grid; grid-template-columns: 60px 1fr; gap: 6px; align-items: center; }
  .ipbox { display: flex; gap: 4px; align-items: center; min-width: 0; }
  input:not([type="checkbox"], [type="range"]) { min-width: 0; width: 100%; padding: 3px 6px; font: 12px "JetBrains Mono", Consolas, monospace; color: var(--text); background: var(--canvas); border: 1px solid var(--border); border-radius: 3px; }
  .ipbox input[type="number"] { width: 46px; }
  aside { display: flex; flex-direction: column; gap: 5px; padding: 8px; border-left: 1px solid var(--border); }
  .tools { width: 90px; flex: none; padding: 6px; overflow: auto; }
  .tools button { flex: none; padding: 0 2px; }
  .sim { width: 283px; flex: none; }
  .head > button { flex: 0 1 auto; }
  .sheet { overflow: auto; background: var(--canvas); border: 1px solid var(--border); }
  .grow { flex: 1; min-height: 0; }
  table { width: 100%; border-collapse: collapse; text-align: left; }
  th { background: var(--btn); }
  th, td { height: 19px; padding: 0 5px; }
  .palette { display: flex; height: 160px; flex: none; border-top: 1px solid var(--border); }
  .palette > div { padding: 8px; border-right: 1px solid var(--border); box-sizing: border-box; }
  .cats { display: grid; grid-template-columns: 1fr 1fr; gap: 7px 6px; align-content: start; width: 230px; }
  .subs { width: 140px; }
  .subs span { display: block; padding: 4px 10px; border-radius: 3px; background: var(--accent); color: #fff; }
  .tiles { flex: 1; display: flex; flex-wrap: wrap; gap: 8px; align-content: start; }
  .tiles p { width: 100%; margin: 0; color: var(--muted); }
  .tile { display: grid; width: 84px; height: 66px; place-content: center; }
  .tile b { color: var(--accent); font-size: 13px; }
  .scen { width: 380px; display: flex; flex-direction: column; gap: 6px; }
  footer { display: flex; justify-content: space-between; align-items: center; height: 21px; flex: none; padding: 0 10px; border-top: 1px solid var(--border); }
  text { fill: var(--text); text-anchor: middle; font-weight: 600; pointer-events: none; }
  .sub { fill: var(--muted); font-size: 10px; font-weight: 400; }
  .cable { stroke: var(--muted); stroke-width: 2; cursor: pointer; }
  .cable.on { stroke: var(--accent); stroke-width: 4; }
  .device { cursor: grab; }
  .device rect { fill: var(--btn); stroke-width: 2; }
  .router rect { stroke: var(--accent); }
  .pc rect { stroke: var(--up); }
  .router .model { fill: var(--accent); }
  .pc .model { fill: var(--up); }
  .device.on rect, .device:focus-visible rect { fill: var(--soft); stroke-width: 3; }
  .lamp { fill: var(--up); stroke: var(--canvas); }
  .packet { fill: #f2c200; }
  .flap { fill: none; stroke: #5c4a00; }
  .ok { color: var(--up); }
  .fail { color: var(--down); }
</style>
