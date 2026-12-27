<script lang="ts">
  import { complete, exec, type Device } from "./cli";

  let { device, onping, onchange, onclose }: { device: Device; onping: (ip: string) => Promise<string>; onchange: () => void; onclose: () => void } = $props();

  // shortcut: input biasa, bukan xterm.js; ganti jika butuh kursor/ANSI
  let log = $state<string[]>(["Ketik ? untuk bantuan. Tab melengkapi, ↑↓ riwayat, Ctrl+L bersihkan."]);
  let line = $state("");
  let history: string[] = [];
  let at = 0;
  let screen: HTMLDivElement;

  $effect(() => {
    log.length;
    screen.scrollTop = screen.scrollHeight;
  });

  const prompt = $derived(`[admin@${device.name}] > `);

  async function enter() {
    const text = line.trim();
    log.push(prompt + text);
    line = "";
    if (!text) return;
    history.push(text);
    at = history.length;
    const result = exec(device, text);
    if (result.ping) log.push(await onping(result.ping));
    else {
      if (result.out) log.push(result.out);
      if (/\b(add|remove|set)\b/.test(text)) onchange();
    }
  }

  function keys(e: KeyboardEvent) {
    e.stopPropagation();
    if (e.key === "Enter") enter();
    else if (e.key === "Tab" && line) {
      e.preventDefault();
      const found = complete(line);
      if (found.length === 1) line = found[0] + " ";
      else if (found.length) log.push(found.join("\n"));
    } else if (e.key === "ArrowUp" || e.key === "ArrowDown") {
      e.preventDefault();
      at = Math.min(history.length, Math.max(0, at + (e.key === "ArrowUp" ? -1 : 1)));
      line = history[at] ?? "";
    } else if (e.ctrlKey && e.key === "l") {
      e.preventDefault();
      log = [];
    }
  }
</script>

<section>
  <h2>Terminal — {device.name}<button aria-label="Tutup terminal" onclick={onclose}>✕</button></h2>
  <div bind:this={screen}>
    {#each log as entry}<pre>{entry}</pre>{/each}
    <label>{prompt}<!-- svelte-ignore a11y_autofocus --><input autofocus spellcheck="false" bind:value={line} onkeydown={keys} /></label>
  </div>
</section>

<style>
  section { position: absolute; left: 8px; bottom: 8px; width: min(600px, calc(100% - 16px)); height: 300px; max-height: calc(100% - 16px); display: flex; flex-direction: column; background: #111418; color: #e6e9ee; border: 2px solid var(--accent); border-radius: 5px; }
  h2 { display: flex; justify-content: space-between; margin: 0; padding: 3px 8px; font-size: 12px; background: var(--surface); color: var(--text); }
  button { background: none; border: 0; color: inherit; cursor: pointer; }
  div { flex: 1; overflow: auto; padding: 6px 8px; }
  pre, label, input { margin: 0; font: 12px/1.4 "JetBrains Mono", Consolas, monospace; white-space: pre-wrap; }
  label { display: flex; white-space: pre; }
  input { flex: 1; min-width: 0; padding: 0; border: 0; outline: 0; background: none; color: inherit; }
</style>
