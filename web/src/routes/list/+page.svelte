<script lang="ts">
  import { onMount } from 'svelte';
  import { defaultCardsClient } from '$lib/api/cards';
  import type { Card } from '$lib/api/types';
  import { createFilterStore } from '$lib/stores/filters.svelte';
  import FilterSidebar from '$lib/components/FilterSidebar.svelte';
  import CardDetail from '$lib/components/CardDetail.svelte';

  const filters = createFilterStore();

  let cards = $state<Card[]>([]);
  let loadError = $state<string | undefined>(undefined);
  let selected = $state<Card | undefined>(undefined);

  async function reload() {
    try {
      cards = await defaultCardsClient.list(filters.params);
      loadError = undefined;
    } catch (err) {
      loadError = err instanceof Error ? err.message : String(err);
    }
  }

  onMount(reload);
  // Re-fetch whenever any filter changes.
  $effect(() => {
    void filters.value;
    void filters.value.tags;
    void reload();
  });
</script>

<svelte:head>
  <title>kcard — list</title>
</svelte:head>

<div class="flex min-h-screen bg-bg text-text">
  <FilterSidebar store={filters} />
  <main class="flex-1 overflow-x-auto p-6">
    <header class="mb-4 flex items-center justify-between">
      <h1 class="text-lg font-semibold">Cards <span class="ml-2 text-sm text-muted" data-testid="result-count">{cards.length}</span></h1>
      <a href="/" class="text-sm text-accent hover:underline">← Board view</a>
    </header>

    {#if loadError}
      <p class="text-sm text-red-400" role="alert">{loadError}</p>
    {/if}

    {#if cards.length === 0}
      <p class="text-muted" data-testid="empty-state">No cards match the current filters.</p>
    {:else}
      <table class="w-full text-left text-sm">
        <thead class="border-b border-surface-hi text-muted">
          <tr>
            <th class="py-2 pr-4">Title</th>
            <th class="py-2 pr-4">Status</th>
            <th class="py-2 pr-4">Project</th>
            <th class="py-2 pr-4">Category</th>
            <th class="py-2 pr-4">Tags</th>
            <th class="py-2 pr-4">Updated</th>
          </tr>
        </thead>
        <tbody>
          {#each cards as card (card.id)}
            <tr
              class="cursor-pointer border-b border-surface-hi/50 hover:bg-surface"
              data-card-id={card.id}
              onclick={() => (selected = card)}
            >
              <td class="py-2 pr-4">
                {card.title}
                {#if card.archived}
                  <span class="ml-1 rounded bg-surface-hi px-1 text-xs text-muted">archived</span>
                {/if}
              </td>
              <td class="py-2 pr-4">{card.status}</td>
              <td class="py-2 pr-4">{card.project ?? ''}</td>
              <td class="py-2 pr-4">{card.category ?? ''}</td>
              <td class="py-2 pr-4">{card.tags.join(', ')}</td>
              <td class="py-2 pr-4">{new Date(card.updated_at).toLocaleDateString()}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
  </main>
  <CardDetail
    card={selected}
    onClose={() => (selected = undefined)}
    onUpdated={(c) => {
      cards = cards.map((x) => (x.id === c.id ? c : x));
      selected = c;
    }}
    onDeleted={(id) => {
      cards = cards.filter((x) => x.id !== id);
    }}
  />
</div>
