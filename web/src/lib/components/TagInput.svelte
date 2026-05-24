<script lang="ts">
  import { defaultMetadataClient, type MetadataClient } from '$lib/api/metadata';
  import { onMount } from 'svelte';

  type Props = {
    value: string[];
    metadata?: MetadataClient;
    onChange: (next: string[]) => void;
  };
  let { value = $bindable([]), metadata = defaultMetadataClient, onChange }: Props = $props();

  let available = $state<string[]>([]);
  let draft = $state('');

  onMount(async () => {
    try {
      available = await metadata.tags();
    } catch {
      available = [];
    }
  });

  const suggestions = $derived(
    draft.trim()
      ? available.filter(
          (t) => t.toLowerCase().includes(draft.toLowerCase()) && !value.includes(t),
        )
      : [],
  );

  function commit(tag: string) {
    const t = tag.trim();
    if (!t || value.includes(t)) {
      draft = '';
      return;
    }
    const next = [...value, t];
    value = next;
    onChange(next);
    draft = '';
  }

  function remove(tag: string) {
    const next = value.filter((t) => t !== tag);
    value = next;
    onChange(next);
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === 'Enter' || e.key === ',') {
      e.preventDefault();
      commit(draft);
    } else if (e.key === 'Backspace' && !draft && value.length) {
      remove(value[value.length - 1]);
    }
  }
</script>

<div class="flex flex-wrap items-center gap-1 rounded border border-surface-hi bg-bg px-2 py-1">
  {#each value as tag (tag)}
    <span class="flex items-center gap-1 rounded bg-surface-hi px-1.5 py-0.5 text-xs">
      {tag}
      <button
        type="button"
        class="text-muted hover:text-text"
        aria-label={`Remove ${tag}`}
        onclick={() => remove(tag)}>×</button
      >
    </span>
  {/each}
  <input
    type="text"
    class="min-w-[8rem] flex-1 bg-transparent text-sm text-text outline-none"
    placeholder="add tag…"
    data-testid="tag-input"
    bind:value={draft}
    onkeydown={onKey}
    onblur={() => commit(draft)}
  />
</div>
{#if suggestions.length}
  <ul class="mt-1 flex flex-wrap gap-1" data-testid="tag-suggestions">
    {#each suggestions.slice(0, 6) as s (s)}
      <button
        type="button"
        class="rounded border border-surface-hi px-1.5 py-0.5 text-xs text-muted hover:text-text"
        onclick={() => commit(s)}
      >
        {s}
      </button>
    {/each}
  </ul>
{/if}
