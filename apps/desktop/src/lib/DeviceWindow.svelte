<script lang="ts">
  import { exec, type Device } from "./cli";

  let { device, peers, onchange, onterminal, onclose }: { device: Device; peers: string[]; onchange: () => void; onterminal: () => void; onclose: () => void } = $props();

  type Page = { cols: string[]; rows: () => (string | number)[][]; fields: [string, string, (string[] | "iface" | "port")?][]; add: (v: string[]) => string; remove?: string };
  const pages: Record<string, Page> = {
    Interfaces: {
      cols: ["Name", "Type", "VLAN ID"],
      rows: () => [...device.ifaces.map((_, n) => [`ether${n + 1}`, "Ethernet", ""]), ...(device.subs ?? []).map((s) => [`vlan${s.vlan}`, "VLAN", s.vlan])],
      fields: [["VLAN ID", "1-4094"], ["Interface", "", "port"]],
      add: ([id, port]) => `interface vlan add vlan-id=${id} interface=${port}`,
    },
    Addresses: {
      cols: ["Address", "Interface"],
      // urutan baris sama dengan `ip address print`, supaya nomor remove cocok
      rows: () => [...device.ifaces.flatMap((i, n) => (i.ip ? [[`${i.ip}/${i.prefix}`, `ether${n + 1}`]] : [])), ...(device.subs ?? []).filter((s) => s.ip).map((s) => [`${s.ip}/${s.prefix}`, `vlan${s.vlan}`])],
      fields: [["Address", "alamat/prefix"], ["Interface", "", "iface"]],
      add: ([a, i]) => `ip address add address=${a} interface=${i}`,
      remove: "ip address remove",
    },
    Routes: {
      cols: ["Dst. Address", "Gateway"],
      rows: () => (device.routes ?? []).map((r) => [`${r.dst}/${r.prefix}`, r.via]),
      fields: [["Dst. Address", "alamat/prefix"], ["Gateway", "alamat"]],
      add: ([d, g]) => `ip route add dst-address=${d} gateway=${g}`,
      remove: "ip route remove",
    },
    Firewall: {
      cols: ["Chain", "Action", "Src. Address", "Dst. Address"],
      rows: () => (device.filters ?? []).map((f) => [f.chain, f.action, f.src, f.dst]),
      fields: [["Chain", "", ["forward", "input"]], ["Action", "", ["drop", "accept"]], ["Src. Address", "kosong = semua"], ["Dst. Address", "kosong = semua"]],
      add: ([c, a, s, d]) => `ip firewall filter add chain=${c} action=${a}${s ? ` src-address=${s}` : ""}${d ? ` dst-address=${d}` : ""}`,
      remove: "ip firewall filter remove",
    },
    NAT: {
      cols: ["Chain", "Action", "Out. Interface"],
      rows: () => (device.nat ?? []).map((n) => ["srcnat", "masquerade", n]),
      fields: [["Out. Interface", "", "iface"]],
      add: ([o]) => `ip firewall nat add chain=srcnat action=masquerade out-interface=${o}`,
      remove: "ip firewall nat remove",
    },
  };

  let tab = $state("Physical");
  let name = $state("Interfaces");
  let selected = $state(-1);
  let values = $state<string[]>([]);
  let adding = $state(false);
  let error = $state("");
  const page = $derived(pages[name]);
  const rows = $derived(page.rows());

  // Pilihan diambil dari interface yang benar-benar dimiliki perangkat.
  function options(kind: string[] | "iface" | "port") {
    if (Array.isArray(kind)) return kind;
    const ports = device.ifaces.map((_, n) => `ether${n + 1}`);
    return kind === "port" ? ports : [...ports, ...(device.subs ?? []).map((s) => `vlan${s.vlan}`)];
  }

  function pick(p: string) {
    name = p;
    selected = -1;
    adding = false;
    error = "";
  }

  function run(command: string) {
    error = exec(device, command).out;
    if (!error) {
      adding = false;
      selected = -1;
      onchange();
    }
  }
</script>

<section role="dialog" aria-label={device.name}>
  <h2>{device.name}<button aria-label="Tutup" onclick={onclose}>✕</button></h2>
  <nav>
    <button class={[tab === "Physical" && "on"]} onclick={() => (tab = "Physical")}>Physical</button>
    <button class={[tab === "WinBox" && "on"]} disabled={!device.router} onclick={() => (tab = "WinBox")}>WinBox</button>
    <button disabled={!device.router} onclick={onterminal}>Terminal</button>
    <button class={[tab === "Attributes" && "on"]} onclick={() => (tab = "Attributes")}>Attributes</button>
  </nav>

  {#if tab === "Physical"}
    <b>Panel belakang</b>
    <div class="ports">
      {#each device.ifaces as _, n}
        <div><span class={peers[n] ? "ok" : ""}>●</span><i></i><small>ether{n + 1}</small></div>
      {/each}
    </div>
    <table>
      <thead><tr><th>Port</th><th>Status</th><th>Terhubung ke</th></tr></thead>
      <tbody>{#each device.ifaces as _, n}<tr><td>ether{n + 1}</td><td class={peers[n] ? "ok" : ""}>{peers[n] ? "up" : "—"}</td><td>{peers[n] || "—"}</td></tr>{/each}</tbody>
    </table>
  {:else if tab === "Attributes"}
    <table>
      <thead><tr><th>Atribut</th><th>Nilai</th></tr></thead>
      <tbody>
        <tr><td>Nama (identity)</td><td>{device.name}</td></tr>
        <tr><td>Model</td><td>{device.router ? "hEX (RB750Gr3)" : device.switch ? "CRS" : "PC"}</td></tr>
        <tr><td>Posisi di workspace</td><td>{Math.round(device.x)}, {Math.round(device.y)}</td></tr>
      </tbody>
    </table>
  {:else}
    <div class="winbox">
      <aside>{#each Object.keys(pages) as p}<button class={[name === p && "on"]} onclick={() => pick(p)}>{p}</button>{/each}<button onclick={onterminal}>New Terminal</button></aside>
      <div>
        <p>
          <button aria-label="Add" onclick={() => { adding = true; values = page.fields.map((f) => (f[2] ? options(f[2])[0] : "")); }}>+</button>
          <button aria-label="Remove" disabled={!page.remove || selected < 0} onclick={() => run(`${page.remove} ${selected}`)}>−</button>
        </p>
        {#if adding}
          <form onsubmit={(e) => { e.preventDefault(); run(page.add(values.map((v) => v.trim()))); }}>
            {#each page.fields as f, k}<label>{f[0]}{#if f[2]}<select bind:value={values[k]}>{#each options(f[2]) as o}<option>{o}</option>{/each}</select>{:else}<input placeholder={f[1]} bind:value={values[k]} />{/if}</label>{/each}
            <button class="on">OK</button><button type="button" onclick={() => (adding = false)}>Cancel</button>
          </form>
        {/if}
        {#if error}<p class="fail" role="alert">{error}</p>{/if}
        <table>
          <thead><tr>{#each page.cols as c}<th>{c}</th>{/each}</tr></thead>
          <tbody>
            {#each rows as row, k}
              <tr class={[selected === k && "on"]} tabindex="0" onclick={() => (selected = k)} onkeydown={(e) => e.key === "Enter" && (selected = k)}>{#each row as cell}<td>{cell}</td>{/each}</tr>
            {/each}
          </tbody>
        </table>
        <small>{rows.length} items</small>
      </div>
    </div>
  {/if}
</section>

<style>
  section { position: absolute; top: 8px; left: 8px; width: min(660px, calc(100% - 16px)); max-height: calc(100% - 16px); overflow: auto; box-sizing: border-box; display: flex; flex-direction: column; gap: 8px; padding: 0 10px 10px; background: var(--surface); border: 2px solid var(--accent); border-radius: 5px; }
  h2 { display: flex; justify-content: space-between; margin: 0 -10px; padding: 4px 10px; font-size: 12px; border-bottom: 1px solid var(--border); }
  h2 button { border: 0; background: none; }
  button { padding: 3px 10px; font: inherit; color: var(--text); background: var(--btn); border: 1px solid var(--border); border-radius: 3px; cursor: pointer; }
  button:disabled { opacity: 0.45; cursor: default; }
  .on { background: var(--soft); }
  .ports { display: flex; gap: 12px; padding: 10px; border: 1px solid var(--border); border-radius: 5px; }
  .ports div { display: grid; justify-items: center; gap: 4px; }
  i { width: 44px; height: 30px; background: var(--canvas); border: 1px solid var(--border); border-radius: 3px; }
  table { width: 100%; border-collapse: collapse; text-align: left; background: var(--canvas); border: 1px solid var(--border); }
  th { background: var(--btn); }
  th, td { height: 19px; padding: 0 6px; }
  .winbox { display: flex; gap: 10px; min-height: 240px; }
  aside { display: flex; flex-direction: column; gap: 3px; width: 110px; }
  aside button { border: 0; text-align: left; }
  .winbox > div { flex: 1; min-width: 0; }
  p { margin: 0 0 6px; }
  form { display: flex; flex-wrap: wrap; gap: 6px; align-items: end; margin-bottom: 6px; }
  label { display: grid; gap: 2px; }
  input { width: 130px; padding: 3px 6px; color: var(--text); background: var(--canvas); border: 1px solid var(--border); border-radius: 3px; font: 12px "JetBrains Mono", Consolas, monospace; }
  .ok { color: var(--up); }
  .fail { color: var(--down); }
</style>
