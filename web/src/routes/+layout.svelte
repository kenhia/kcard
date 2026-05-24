<script lang="ts">
  import '../app.css';
  import { onMount } from 'svelte';
  import { configStore } from '$lib/stores/config.svelte';

  let { children } = $props();

  onMount(() => {
    void configStore.refresh();
  });
</script>

{@render children()}
