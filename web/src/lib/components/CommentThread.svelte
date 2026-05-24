<script lang="ts">
  import { onMount } from 'svelte';
  import {
    defaultCommentsClient,
    type Comment,
    type CommentsClient,
  } from '$lib/api/comments';

  type Props = {
    cardId: number;
    client?: CommentsClient;
  };
  let { cardId, client = defaultCommentsClient }: Props = $props();

  let comments = $state<Comment[]>([]);
  let draft = $state('');
  let editingId = $state<number | undefined>(undefined);
  let editingBody = $state('');
  let loadError = $state<string | undefined>(undefined);
  let busy = $state(false);

  async function reload() {
    try {
      comments = await client.list(cardId);
      loadError = undefined;
    } catch (err) {
      loadError = err instanceof Error ? err.message : String(err);
    }
  }

  onMount(reload);
  $effect(() => {
    // Re-fetch when the active card changes.
    void cardId;
    void reload();
  });

  async function submit() {
    const body = draft.trim();
    if (!body || busy) return;
    busy = true;
    try {
      const created = await client.create(cardId, body);
      comments = [...comments, created];
      draft = '';
    } finally {
      busy = false;
    }
  }

  function startEdit(c: Comment) {
    editingId = c.id;
    editingBody = c.body;
  }

  async function saveEdit() {
    if (editingId === undefined) return;
    const id = editingId;
    const updated = await client.update(id, editingBody);
    comments = comments.map((c) => (c.id === id ? updated : c));
    editingId = undefined;
    editingBody = '';
  }

  async function remove(c: Comment) {
    if (!confirm(`Delete this comment?`)) return;
    await client.delete(c.id);
    comments = comments.filter((x) => x.id !== c.id);
  }

  function wasEdited(c: Comment): boolean {
    return new Date(c.updated_at).getTime() > new Date(c.created_at).getTime() + 1000;
  }
</script>

<section class="mt-6">
  <h3 class="mb-2 text-sm font-medium text-muted">Comments ({comments.length})</h3>
  {#if loadError}
    <p class="text-xs text-red-400" role="alert">{loadError}</p>
  {/if}
  <ul class="space-y-3" data-testid="comment-list">
    {#each comments as c (c.id)}
      <li class="rounded border border-surface-hi bg-bg p-2 text-sm" data-comment-id={c.id}>
        {#if editingId === c.id}
          <textarea
            class="w-full rounded border border-surface-hi bg-surface p-1 text-sm"
            rows="3"
            bind:value={editingBody}
            data-testid="comment-edit-textarea"
          ></textarea>
          <div class="mt-1 flex justify-end gap-2 text-xs">
            <button type="button" class="text-muted" onclick={() => (editingId = undefined)}
              >Cancel</button
            >
            <button type="button" class="text-accent" onclick={saveEdit}>Save</button>
          </div>
        {:else}
          <pre class="whitespace-pre-wrap text-text">{c.body}</pre>
          <div class="mt-1 flex items-center justify-between text-xs text-muted">
            <span>
              {new Date(c.created_at).toLocaleString()}
              {#if wasEdited(c)}
                <span data-testid="edited-marker">· edited</span>
              {/if}
            </span>
            <span class="flex gap-2">
              <button type="button" class="hover:text-text" onclick={() => startEdit(c)}>edit</button>
              <button type="button" class="hover:text-text" onclick={() => remove(c)}>delete</button>
            </span>
          </div>
        {/if}
      </li>
    {/each}
  </ul>
  <form
    class="mt-3 flex flex-col gap-2"
    onsubmit={(e) => {
      e.preventDefault();
      void submit();
    }}
  >
    <textarea
      class="w-full rounded border border-surface-hi bg-bg p-2 text-sm text-text"
      rows="2"
      placeholder="Add a comment…"
      bind:value={draft}
      data-testid="comment-new-textarea"
    ></textarea>
    <div class="flex justify-end">
      <button
        type="submit"
        class="rounded bg-accent px-3 py-1 text-sm text-bg disabled:opacity-50"
        disabled={!draft.trim() || busy}
        data-testid="comment-submit"
      >
        Post
      </button>
    </div>
  </form>
</section>
