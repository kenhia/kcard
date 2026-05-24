<script lang="ts">
  import type { Card, CardPatchBody, CardStatus } from '$lib/api/types';
  import { CARD_STATUSES } from '$lib/api/types';
  import { defaultCardsClient, type CardsClient } from '$lib/api/cards';
  import { renderMarkdown } from '$lib/markdown';
  import { configStore } from '$lib/stores/config.svelte';
  import TagInput from './TagInput.svelte';
  import CommentThread from './CommentThread.svelte';
  import ConfirmDeleteModal from './ConfirmDeleteModal.svelte';

  type Props = {
    card?: Card;
    client?: CardsClient;
    onClose: () => void;
    onUpdated?: (card: Card) => void;
    onDeleted?: (id: number) => void;
  };
  let {
    card,
    client = defaultCardsClient,
    onClose,
    onUpdated,
    onDeleted,
  }: Props = $props();

  let title = $state('');
  let status = $state<CardStatus>('Backlog');
  let project = $state('');
  let category = $state('');
  let tags = $state<string[]>([]);
  let description = $state('');
  let showPreview = $state(false);
  let saving = $state(false);
  let saveError = $state<string | undefined>(undefined);
  let confirmingDelete = $state(false);

  $effect(() => {
    if (!card) return;
    title = card.title;
    status = card.status;
    project = card.project ?? '';
    category = card.category ?? '';
    tags = [...card.tags];
    description = card.description;
    saveError = undefined;
  });

  function buildPatch(c: Card): CardPatchBody {
    const patch: CardPatchBody = {};
    if (title.trim() !== c.title) patch.title = title.trim();
    if (status !== c.status) patch.status = status;
    const np = project.trim() === '' ? null : project.trim();
    const nc = category.trim() === '' ? null : category.trim();
    if (np !== (c.project ?? null)) patch.project = np;
    if (nc !== (c.category ?? null)) patch.category = nc;
    if (description !== c.description) patch.description = description;
    if (tags.length !== c.tags.length || tags.some((t, i) => t !== c.tags[i])) {
      patch.tags = tags;
    }
    return patch;
  }

  async function save() {
    if (!card || saving) return;
    const patch = buildPatch(card);
    if (Object.keys(patch).length === 0) return;
    saving = true;
    saveError = undefined;
    try {
      const updated = await client.patch(card.id, patch);
      onUpdated?.(updated);
    } catch (err) {
      saveError = err instanceof Error ? err.message : String(err);
    } finally {
      saving = false;
    }
  }

  async function toggleArchive() {
    if (!card) return;
    const updated = card.archived
      ? await client.unarchive(card.id)
      : await client.archive(card.id);
    onUpdated?.(updated);
  }

  async function doDelete() {
    if (!card) return;
    const id = card.id;
    await client.delete(id);
    confirmingDelete = false;
    onDeleted?.(id);
    onClose();
  }
</script>

{#if card}
  <div
    class="fixed inset-0 z-30 flex justify-end bg-black/40"
    onclick={onClose}
    onkeydown={(e) => e.key === 'Escape' && onClose()}
    role="presentation"
  >
    <div
      class="h-full w-full max-w-xl overflow-y-auto border-l border-surface-hi bg-surface p-6 text-text"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => e.stopPropagation()}
      role="dialog"
      aria-modal="true"
      aria-label={card.title}
      tabindex="-1"
    >
      <div class="mb-4 flex items-start justify-between gap-2">
        <input
          class="flex-1 rounded border border-transparent bg-transparent text-xl font-semibold focus:border-surface-hi focus:bg-bg focus:px-2 focus:py-1"
          bind:value={title}
          data-testid="detail-title-input"
        />
        <button type="button" class="text-muted hover:text-text" onclick={onClose} aria-label="Close">×</button>
      </div>

      <div class="grid grid-cols-2 gap-3 text-sm">
        <label class="flex flex-col">
          <span class="text-muted">Status</span>
          <select
            class="rounded border border-surface-hi bg-bg px-2 py-1"
            bind:value={status}
            data-testid="detail-status-select"
          >
            {#each CARD_STATUSES as s (s)}
              <option value={s}>{s}</option>
            {/each}
          </select>
        </label>
        <label class="flex flex-col">
          <span class="text-muted">Project</span>
          <input
            class="rounded border border-surface-hi bg-bg px-2 py-1"
            bind:value={project}
            data-testid="detail-project-input"
          />
        </label>
        <label class="flex flex-col">
          <span class="text-muted">Category</span>
          <input
            class="rounded border border-surface-hi bg-bg px-2 py-1"
            bind:value={category}
            data-testid="detail-category-input"
          />
        </label>
        <div class="flex flex-col">
          <span class="text-muted">Tags</span>
          <TagInput value={tags} onChange={(t) => (tags = t)} />
        </div>
      </div>

      <div class="mt-4">
        <div class="mb-1 flex items-center justify-between">
          <span class="text-muted text-sm">Description (markdown)</span>
          <button
            type="button"
            class="text-xs text-accent"
            onclick={() => (showPreview = !showPreview)}
            data-testid="toggle-preview"
          >
            {showPreview ? 'Edit' : 'Preview'}
          </button>
        </div>
        {#if showPreview}
          <div
            class="prose prose-invert min-h-[6rem] rounded border border-surface-hi bg-bg p-3 text-sm"
            data-testid="detail-preview"
          >
            <!-- eslint-disable-next-line svelte/no-at-html-tags — sanitized by renderMarkdown (DOMPurify) -->
            {@html renderMarkdown(description)}
          </div>
        {:else}
          <textarea
            class="min-h-[8rem] w-full rounded border border-surface-hi bg-bg p-2 text-sm"
            bind:value={description}
            data-testid="detail-description"
          ></textarea>
        {/if}
      </div>

      {#if saveError}
        <p class="mt-2 text-xs text-red-400" role="alert">{saveError}</p>
      {/if}

      <div class="mt-4 flex flex-wrap items-center justify-between gap-2">
        <div class="flex gap-2">
          <button
            type="button"
            class="rounded bg-accent px-3 py-1 text-sm text-bg disabled:opacity-50"
            disabled={saving}
            onclick={save}
            data-testid="detail-save"
          >
            {saving ? 'Saving…' : 'Save'}
          </button>
          <button
            type="button"
            class="rounded border border-surface-hi px-3 py-1 text-sm"
            onclick={toggleArchive}
            data-testid="detail-archive"
          >
            {card.archived ? 'Unarchive' : 'Archive'}
          </button>
        </div>
        {#if configStore.value.enable_destructive_delete}
          <button
            type="button"
            class="rounded border border-red-700 px-3 py-1 text-sm text-red-400 hover:bg-red-900/30"
            onclick={() => (confirmingDelete = true)}
            data-testid="detail-delete"
          >
            Delete forever…
          </button>
        {/if}
      </div>

      <CommentThread cardId={card.id} />
    </div>
  </div>

  <ConfirmDeleteModal
    open={confirmingDelete}
    expected={card.title}
    onCancel={() => (confirmingDelete = false)}
    onConfirm={doDelete}
  />
{/if}
