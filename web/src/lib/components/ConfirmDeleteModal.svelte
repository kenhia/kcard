<script lang="ts">
  type Props = {
    open: boolean;
    expected: string;
    onCancel: () => void;
    onConfirm: () => void | Promise<void>;
  };
  let { open, expected, onCancel, onConfirm }: Props = $props();

  let typed = $state('');
  let busy = $state(false);

  const matches = $derived(typed === expected && expected.length > 0);

  $effect(() => {
    if (!open) {
      typed = '';
      busy = false;
    }
  });

  async function confirm() {
    if (!matches || busy) return;
    busy = true;
    try {
      await onConfirm();
    } finally {
      busy = false;
    }
  }
</script>

{#if open}
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/60"
    onclick={onCancel}
    onkeydown={(e) => e.key === 'Escape' && onCancel()}
    role="presentation"
  >
    <div
      class="w-full max-w-md rounded-lg bg-surface p-6 text-text shadow-2xl"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => e.stopPropagation()}
      role="dialog"
      aria-modal="true"
      aria-labelledby="confirm-delete-title"
      tabindex="-1"
    >
      <h2 id="confirm-delete-title" class="mb-2 text-lg font-semibold">Delete card</h2>
      <p class="text-sm text-muted">
        This is irreversible. Type the card title to confirm:
      </p>
      <p class="mt-1 mb-3 font-mono text-sm" data-testid="confirm-expected">{expected}</p>
      <input
        type="text"
        class="w-full rounded border border-surface-hi bg-bg px-2 py-1 text-text"
        bind:value={typed}
        data-testid="confirm-input"
        placeholder="type the title"
      />
      <div class="mt-4 flex justify-end gap-2">
        <button
          type="button"
          class="rounded border border-surface-hi px-3 py-1 text-sm"
          onclick={onCancel}>Cancel</button
        >
        <button
          type="button"
          class="rounded bg-red-600 px-3 py-1 text-sm text-white disabled:opacity-40"
          disabled={!matches || busy}
          data-testid="confirm-delete-button"
          onclick={confirm}
        >
          Delete forever
        </button>
      </div>
    </div>
  </div>
{/if}
