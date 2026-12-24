<script lang="ts">
  import { extension } from "./lib/format";
  let { title, files = 1 }: { title: string; files?: number } = $props();
  const ext = $derived(extension(title));
  const folder = $derived(!ext);
  const tints: Record<string, string> = {
    mov: "#8a3ffc", mp4: "#8a3ffc", mkv: "#8a3ffc", mp3: "#ee2f7b", wav: "#ee2f7b", flac: "#ee2f7b",
    pdf: "#e0312b", key: "#f07a13", ppt: "#f07a13", pptx: "#f07a13", doc: "#2f62ff", docx: "#2f62ff", pages: "#f07a13",
    xls: "#0fa678", xlsx: "#0fa678", csv: "#0fa678", jpg: "#0a95c9", jpeg: "#0a95c9", png: "#0a95c9", heic: "#0a95c9", webp: "#0a95c9",
    zip: "#6b7382", rar: "#6b7382", dmg: "#6b7382", exe: "#6b7382",
  };
  const uid = $props.id();
</script>

<svg viewBox="0 0 64 72" aria-hidden="true">
  <defs>
    <linearGradient id="{uid}p" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" /><stop offset="1" stop-color="#e6e7ec" /></linearGradient>
    <linearGradient id="{uid}f" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#7cc0ff" /><stop offset="1" stop-color="#3d8ff5" /></linearGradient>
  </defs>
  {#if folder}
    <path d="M4 20a6 6 0 0 1 6-6h13.5c2 0 3.8.9 5 2.5l3 4H54a6 6 0 0 1 6 6V54a6 6 0 0 1-6 6H10a6 6 0 0 1-6-6z" fill="#2c74d8" />
    <path d="M12 23h40v20H12z" fill="#fff" opacity=".9" />
    <path d="M4 32a6 6 0 0 1 6-6h44a6 6 0 0 1 6 6v22a6 6 0 0 1-6 6H10a6 6 0 0 1-6-6z" fill="url(#{uid}f)" />
    <path d="M4.5 32a5.5 5.5 0 0 1 5.5-5.5h44a5.5 5.5 0 0 1 5.5 5.5" fill="none" stroke="#fff" stroke-opacity=".6" />
  {:else}
    {#if files > 1}<path d="M16 8h26l14 14v36a6 6 0 0 1-6 6H16a6 6 0 0 1-6-6V14a6 6 0 0 1 6-6z" fill="#c3c6d0" transform="rotate(7 32 36)" />{/if}
    <path d="M14 4h25l15 15v43a6 6 0 0 1-6 6H14a6 6 0 0 1-6-6V10a6 6 0 0 1 6-6z" fill="url(#{uid}p)" stroke="#000" stroke-opacity=".13" />
    <path d="M39 4l15 15H43a4 4 0 0 1-4-4z" fill="#c9ccd6" />
    <path d="M16 30h30M16 37h22" stroke="#c9ccd6" stroke-width="2.5" stroke-linecap="round" />
    <rect x="8" y="46" width="46" height="15" fill={tints[ext] ?? "#51586a"} />
    <text x="31" y="57.3" text-anchor="middle" fill="#fff" font-size="10.5" font-weight="700" letter-spacing=".3">{ext.toUpperCase()}</text>
  {/if}
</svg>

<style>
  svg { display: block; height: 100%; aspect-ratio: 64 / 72; overflow: visible; filter: drop-shadow(0 3px 5px rgb(0 0 0 / .16)); }
</style>
