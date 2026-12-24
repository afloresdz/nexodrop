<script lang="ts">
  import logo from "./art/logo.svg?raw";
</script>

<!-- La N y el nombre completo. Solo en la bienvenida y en «Acerca de»: la escena es de los equipos. -->
<!-- eslint-disable-next-line svelte/no-at-html-tags -->
<span class="logo">{@html logo}</span>

<style>
  .logo { display: block; }
  .logo > :global(svg) { display: block; height: var(--logo, 26px); }
</style>
