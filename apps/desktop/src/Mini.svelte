<script lang="ts">
  import type { Form, Platform } from "./lib/types";
  import DeviceArt from "./DeviceArt.svelte";
  let { d, size = 20 }: { d: { id: string; look: string; form: Form; platform: Platform }; size?: number } = $props();
</script>

<span class="mini" style="--art-w:auto;--art-h:{size}px"><DeviceArt {d} /></span>

<style>
  .mini { display: inline-block; flex: none; }
</style>
