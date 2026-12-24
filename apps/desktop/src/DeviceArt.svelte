<script lang="ts">
  import type { Snippet } from "svelte";
  import { drawing, skin } from "./lib/art";
  import type { Form, Platform } from "./lib/types";
  import Shot from "./Shot.svelte";

  let { d, online = true, screen: over }: {
    d: { id: string; look: string; form: Form; platform: Platform }; online?: boolean; screen?: Snippet;
  } = $props();
</script>

<Shot name={drawing(d)}>
  {#snippet screen()}
    {#if online}<img src={skin(d.id).wall} alt="" draggable="false" />{/if}
    {@render over?.()}
  {/snippet}
</Shot>

<style>
  img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; }
</style>
