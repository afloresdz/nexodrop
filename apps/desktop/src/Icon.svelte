<script lang="ts" module>
  const all = import.meta.glob<string>([
    "/node_modules/@phosphor-icons/core/assets/bold/{plus,x,check,caret-right,caret-left,caret-down,arrow-down,devices,squares-four,list-bullets,paper-plane-tilt}-bold.svg",
    "/node_modules/@phosphor-icons/core/assets/regular/{gear-six,copy,clipboard-text,link-simple,folder-open,folder-simple,file,download-simple}.svg",
    "/node_modules/@phosphor-icons/core/assets/fill/{eye,eye-slash,globe-hemisphere-west,lightning,warning-circle}-fill.svg",
  ], { eager: true, query: "?raw", import: "default" });
  const icons = new Map(Object.entries(all).map(([path, svg]) => [path.split("/").pop()!.replace(/(-bold|-fill)?\.svg$/, ""), svg]));
</script>

<script lang="ts">
  let { name, size = 18 }: { name: string; size?: number } = $props();
</script>

<i aria-hidden="true" style="width:{size}px;height:{size}px">{@html icons.get(name) ?? ""}</i>

<style>
  i { display: inline-block; flex: none; }
  i :global(svg) { display: block; width: 100%; height: 100%; }
</style>
