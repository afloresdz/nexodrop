<script lang="ts">
  import type { Snippet } from "svelte";
  import { artOf, look } from "./lib/art";
  import type { Form, Platform } from "./lib/types";
  import Shot from "./Shot.svelte";

  let { d, online = true, screen: over }: {
    d: { id: string; form: Form; platform: Platform }; online?: boolean; screen?: Snippet;
  } = $props();
</script>

<Shot name={artOf(d.form, d.platform)}>
  {#snippet screen()}
    {#if online}<img src={look(d.id).wall} alt="" draggable="false" />{/if}
    {@render over?.()}
  {/snippet}
</Shot>

<style>
  img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; }
</style>
