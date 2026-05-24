<script lang="ts">
  import { onMount } from 'svelte';
  import CardCreate from '$lib/components/CardCreate.svelte';
  import KanbanBoard from '$lib/components/KanbanBoard.svelte';
  import { defaultCardsClient } from '$lib/api/cards';
  import type { Card } from '$lib/api/types';
  import { createFilterStore } from '$lib/stores/filters.svelte';

  const filters = createFilterStore();
  let cards = $state<Card[]>([]);
  let error = $state<string | null>(null);
  let loading = $state(true);

  async function reload() {
    try {
      // Board view always includes Cut — the Cut column is part of the board.
      cards = await defaultCardsClient.list({
        include_archived: filters.value.showArchived,
        include_cut: true,
      });
      error = null;
    } catch (e) {
      error = (e as Error).message;
    } finally {
      loading = false;
    }
  }

  onMount(reload);
  $effect(() => {
    void filters.value.showArchived;
    void reload();
  });

  function onCreate(card: Card) {
    cards = [...cards, card];
  }
</script>

<div class="min-h-screen bg-bg text-text">
  <div class="flex items-center justify-between gap-4 border-b border-surface-hi p-4">
    <CardCreate {onCreate} />
    <nav class="flex items-center gap-4 text-sm">
      <label class="flex items-center gap-2 text-muted">
        <input
          type="checkbox"
          data-testid="toggle-archived"
          checked={filters.value.showArchived}
          onchange={(e) => filters.update({ showArchived: (e.target as HTMLInputElement).checked })}
        />
        Show archived
      </label>
      <a href="/list" class="text-accent hover:underline">List view →</a>
    </nav>
  </div>
  {#if loading}
    <p class="p-8 text-muted">Loading…</p>
  {:else if error}
    <p class="p-8 text-red-400">Failed to load cards: {error}</p>
  {:else}
    <KanbanBoard bind:cards />
  {/if}
</div>
