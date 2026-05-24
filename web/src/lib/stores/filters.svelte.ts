import type { ListCardsParams } from "$lib/api/types";

export interface FilterState {
  project?: string;
  category?: string;
  tags: string[];
  q?: string;
  showCut: boolean;
  showArchived: boolean;
}

const STORAGE_KEY = "kcard:filters";

function emptyState(): FilterState {
  return { tags: [], showCut: false, showArchived: false };
}

function load(): FilterState {
  if (typeof localStorage === "undefined") return emptyState();
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return emptyState();
    const parsed = JSON.parse(raw) as Partial<FilterState>;
    return {
      project: parsed.project || undefined,
      category: parsed.category || undefined,
      tags: Array.isArray(parsed.tags)
        ? parsed.tags.filter((t) => typeof t === "string")
        : [],
      q: parsed.q || undefined,
      showCut: Boolean(parsed.showCut),
      showArchived: Boolean(parsed.showArchived),
    };
  } catch {
    return emptyState();
  }
}

function persist(state: FilterState) {
  if (typeof localStorage === "undefined") return;
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(state));
  } catch {
    // quota/private-browsing — ignore
  }
}

export function toListParams(state: FilterState): ListCardsParams {
  const params: ListCardsParams = {};
  if (state.project) params.project = state.project;
  if (state.category) params.category = state.category;
  if (state.tags.length) params.tags = state.tags;
  if (state.q) params.q = state.q;
  if (state.showCut) params.include_cut = true;
  if (state.showArchived) params.include_archived = true;
  return params;
}

export function createFilterStore(initial?: FilterState) {
  let state = $state<FilterState>(initial ?? load());

  return {
    get value() {
      return state;
    },
    get params() {
      return toListParams(state);
    },
    set(next: FilterState) {
      state = next;
      persist(state);
    },
    update(patch: Partial<FilterState>) {
      state = { ...state, ...patch };
      persist(state);
    },
    toggleTag(tag: string) {
      const tags = state.tags.includes(tag)
        ? state.tags.filter((t) => t !== tag)
        : [...state.tags, tag];
      state = { ...state, tags };
      persist(state);
    },
    reset() {
      state = emptyState();
      persist(state);
    },
  };
}

export type FilterStore = ReturnType<typeof createFilterStore>;
