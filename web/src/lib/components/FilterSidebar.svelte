<script lang="ts">
  import type { FilterStore } from '$lib/stores/filters.svelte';
  import { defaultMetadataClient, type MetadataClient } from '$lib/api/metadata';
  import { onMount } from 'svelte';

  type Props = {
    store: FilterStore;
    metadata?: MetadataClient;
  };
  let { store, metadata = defaultMetadataClient }: Props = $props();

  let projects = $state<string[]>([]);
  let categories = $state<string[]>([]);
  let tags = $state<string[]>([]);
  let loadError = $state<string | undefined>(undefined);

  onMount(async () => {
    try {
      [projects, categories, tags] = await Promise.all([
        metadata.projects(),
        metadata.categories(),
        metadata.tags(),
      ]);
    } catch (err) {
      loadError = err instanceof Error ? err.message : String(err);
    }
  });

  function onSearch(e: Event) {
    const value = (e.target as HTMLInputElement).value;
    store.update({ q: value || undefined });
  }
  function onProject(e: Event) {
    const value = (e.target as HTMLSelectElement).value;
    store.update({ project: value || undefined });
  }
  function onCategory(e: Event) {
    const value = (e.target as HTMLSelectElement).value;
    store.update({ category: value || undefined });
  }
</script>

<aside class="flex w-64 flex-col gap-4 border-r border-surface-hi bg-surface p-4 text-sm">
  <div>
    <label for="filter-q" class="mb-1 block text-muted">Search</label>
    <input
      id="filter-q"
      type="search"
      data-testid="filter-search"
      class="w-full rounded border border-surface-hi bg-bg px-2 py-1 text-text"
      value={store.value.q ?? ''}
      oninput={onSearch}
      placeholder="title or description..."
    />
  </div>

  <div>
    <label for="filter-project" class="mb-1 block text-muted">Project</label>
    <select
      id="filter-project"
      data-testid="filter-project"
      class="w-full rounded border border-surface-hi bg-bg px-2 py-1 text-text"
      value={store.value.project ?? ''}
      onchange={onProject}
    >
      <option value="">— any —</option>
      {#each projects as p (p)}
        <option value={p}>{p}</option>
      {/each}
    </select>
  </div>

  <div>
    <label for="filter-category" class="mb-1 block text-muted">Category</label>
    <select
      id="filter-category"
      data-testid="filter-category"
      class="w-full rounded border border-surface-hi bg-bg px-2 py-1 text-text"
      value={store.value.category ?? ''}
      onchange={onCategory}
    >
      <option value="">— any —</option>
      {#each categories as c (c)}
        <option value={c}>{c}</option>
      {/each}
    </select>
  </div>

  <fieldset class="border-0 p-0">
    <legend class="mb-1 text-muted">Tags (AND)</legend>
    <div class="flex flex-wrap gap-1" data-testid="filter-tags">
      {#each tags as t (t)}
        {@const active = store.value.tags.includes(t)}
        <button
          type="button"
          class="rounded border px-2 py-0.5 text-xs"
          class:bg-accent={active}
          class:text-bg={active}
          class:border-accent={active}
          class:border-surface-hi={!active}
          onclick={() => store.toggleTag(t)}
        >
          {t}
        </button>
      {/each}
      {#if tags.length === 0}
        <span class="text-muted">no tags yet</span>
      {/if}
    </div>
  </fieldset>

  <label class="flex items-center gap-2 text-muted">
    <input
      type="checkbox"
      data-testid="toggle-cut"
      checked={store.value.showCut}
      onchange={(e) => store.update({ showCut: (e.target as HTMLInputElement).checked })}
    />
    Show Cut
  </label>
  <label class="flex items-center gap-2 text-muted">
    <input
      type="checkbox"
      data-testid="toggle-archived"
      checked={store.value.showArchived}
      onchange={(e) => store.update({ showArchived: (e.target as HTMLInputElement).checked })}
    />
    Show Archived
  </label>

  {#if loadError}
    <p class="text-xs text-red-400" role="alert">Failed to load metadata: {loadError}</p>
  {/if}

  <button
    type="button"
    class="mt-2 rounded border border-surface-hi px-2 py-1 text-xs text-muted hover:text-text"
    onclick={() => store.reset()}
  >
    Reset filters
  </button>
</aside>
