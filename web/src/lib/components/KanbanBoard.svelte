<script lang="ts">
  import { dndzone, type DndEvent } from 'svelte-dnd-action';
  import type { Card, CardStatus } from '$lib/api/types';
  import { CARD_STATUSES } from '$lib/api/types';
  import type { CardsClient } from '$lib/api/cards';
  import { defaultCardsClient } from '$lib/api/cards';
  import { groupByStatus } from '$lib/stores/cards.svelte';
  import CardDetail from './CardDetail.svelte';

  type Props = {
    cards: Card[];
    client?: CardsClient;
    onChange?: (cards: Card[]) => void;
  };
  let { cards = $bindable([]), client = defaultCardsClient, onChange }: Props = $props();

  const columns = $derived(groupByStatus(cards));

  let selected = $state<Card | undefined>(undefined);
  // Snapshot of `cards` taken on the first consider event of a drag, so that
  // finalize can compare against the pre-drag status (handleSort mutates
  // cards optimistically, erasing the original status).
  let dragSnapshot: Card[] | undefined = undefined;

  function broadcast(next: Card[]) {
    cards = next;
    onChange?.(next);
  }

  function handleSort(status: CardStatus, e: CustomEvent<DndEvent<Card>>) {
    if (!dragSnapshot) dragSnapshot = cards.slice();
    // Optimistic intra-list reorder; apply column-scoped order to `cards`.
    const reordered = e.detail.items.map((c) => ({ ...c, status }));
    const others = cards.filter((c) => c.status !== status);
    broadcast([...others, ...reordered]);
  }

  async function handleFinalize(status: CardStatus, e: CustomEvent<DndEvent<Card>>) {
    const id = Number(e.detail.info.id);
    // svelte-dnd-action fires finalize on BOTH the source and destination
    // zones for a cross-column drop. Only the zone that actually contains
    // the dropped card should persist; the other is the source releasing
    // it and will get its own broadcast indirectly via the destination.
    const isDropTarget = e.detail.items.some((c) => c.id === id);
    if (!isDropTarget) return;

    const snapshot = dragSnapshot ?? cards;
    dragSnapshot = undefined;

    const items = e.detail.items.map((c) => ({ ...c, status }));
    const others = cards.filter((c) => c.status !== status);
    broadcast([...others, ...items]);

    const prevStatus = snapshot.find((c) => c.id === id)?.status;
    if (prevStatus === undefined) return;

    if (prevStatus !== status) {
      // Cross-column drop: server auto-ranks to top of the new column.
      await client.patch(id, { status });
      return;
    }

    // Intra-column reorder (FR-033).
    const idx = items.findIndex((c) => c.id === id);
    const placement =
      idx <= 0
        ? { to_top: true as const }
        : idx >= items.length - 1
          ? { after_id: items[items.length - 2].id }
          : { before_id: items[idx + 1].id };
    await client.rank(id, placement);
  }
</script>

<div class="grid grid-cols-1 gap-3 p-4 md:grid-cols-6">
  {#each CARD_STATUSES as status (status)}
    <section
      class="flex flex-col rounded-lg bg-surface p-2 ring-1 ring-white/5"
      data-status={status}
    >
      <header class="mb-2 flex items-baseline justify-between px-1">
        <h2 class="text-sm font-semibold uppercase tracking-wide text-muted">{status}</h2>
        <span class="text-xs text-muted">{columns[status].length}</span>
      </header>
      <div
        class="flex min-h-[4rem] flex-col gap-2"
        use:dndzone={{ items: columns[status], flipDurationMs: 150, dropTargetStyle: {} }}
        onconsider={(e) => handleSort(status, e)}
        onfinalize={(e) => handleFinalize(status, e)}
      >
        {#each columns[status] as card (card.id)}
          <article
            class="rounded-md bg-surface-hi p-3 text-sm text-text shadow-sm ring-1 ring-white/5"
            class:opacity-60={card.archived}
            data-card-id={card.id}
          >
            <div class="font-medium">
              <button
                type="button"
                class="text-left hover:text-accent focus:text-accent focus:outline-none"
                data-testid="card-title"
                onclick={() => (selected = card)}
              >
                {card.title}
              </button>
              {#if card.archived}
                <span
                  class="ml-1 rounded bg-bg px-1 text-xs text-muted"
                  data-testid="archived-badge">archived</span
                >
              {/if}
            </div>
            {#if card.project || card.category}
              <div class="mt-1 flex flex-wrap gap-1">
                {#if card.project}
                  <span
                    class="rounded bg-accent/20 px-1.5 py-0.5 text-xs font-medium text-accent"
                    data-testid="card-project"
                    title="Project">{card.project}</span
                  >
                {/if}
                {#if card.category}
                  <span
                    class="rounded bg-violet-500/20 px-1.5 py-0.5 text-xs font-medium text-violet-300"
                    data-testid="card-category"
                    title="Category">{card.category}</span
                  >
                {/if}
              </div>
            {/if}
            {#if card.tags?.length}
              <div class="mt-1 flex flex-wrap gap-1">
                {#each card.tags as t (t)}
                  <span class="rounded bg-bg px-1.5 py-0.5 text-xs text-muted">{t}</span>
                {/each}
              </div>
            {/if}
          </article>
        {/each}
      </div>
    </section>
  {/each}
</div>

<CardDetail
  card={selected}
  {client}
  onClose={() => (selected = undefined)}
  onUpdated={(c) => {
    broadcast(cards.map((x) => (x.id === c.id ? c : x)));
    selected = c;
  }}
  onDeleted={(id) => {
    broadcast(cards.filter((x) => x.id !== id));
  }}
/>
