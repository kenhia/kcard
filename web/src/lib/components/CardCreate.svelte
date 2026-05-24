<script lang="ts">
  import { defaultCardsClient, type CardsClient } from '$lib/api/cards';
  import type { Card } from '$lib/api/types';

  type Props = {
    client?: CardsClient;
    onCreate?: (card: Card) => void;
  };
  let { client = defaultCardsClient, onCreate }: Props = $props();

  let title = $state('');
  let busy = $state(false);
  let error = $state<string | null>(null);

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    const trimmed = title.trim();
    if (!trimmed) return;
    busy = true;
    error = null;
    try {
      const card = await client.create({ title: trimmed });
      title = '';
      onCreate?.(card);
    } catch (err) {
      error = (err as Error).message;
    } finally {
      busy = false;
    }
  }
</script>

<form class="flex gap-2 border-b border-white/5 bg-surface p-3" onsubmit={submit}>
  <input
    type="text"
    bind:value={title}
    placeholder="New card title…"
    class="flex-1 rounded-md bg-bg px-3 py-2 text-sm text-text outline-none ring-1 ring-white/10 focus:ring-accent"
    aria-label="New card title"
    data-testid="new-card-title"
  />
  <button
    type="submit"
    disabled={busy || !title.trim()}
    class="rounded-md bg-accent px-3 py-2 text-sm font-medium text-bg disabled:opacity-50"
    data-testid="new-card-submit">Add</button
  >
  {#if error}
    <span class="self-center text-xs text-red-400">{error}</span>
  {/if}
</form>
