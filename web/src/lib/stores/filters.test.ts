import { describe, expect, it, beforeEach, afterEach, vi } from "vitest";
import { createFilterStore, toListParams } from "./filters.svelte";

const KEY = "kcard:filters";

describe("filter store", () => {
  beforeEach(() => {
    localStorage.clear();
  });
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("toListParams omits empty values and forwards toggles", () => {
    expect(
      toListParams({ tags: [], showCut: false, showArchived: false }),
    ).toEqual({});
    expect(
      toListParams({
        project: "research",
        category: "paper",
        tags: ["ml", "llm"],
        q: "attention",
        showCut: true,
        showArchived: true,
      }),
    ).toEqual({
      project: "research",
      category: "paper",
      tags: ["ml", "llm"],
      q: "attention",
      include_cut: true,
      include_archived: true,
    });
  });

  it("persists updates to localStorage and reloads them", () => {
    const store = createFilterStore();
    store.update({ project: "home", showArchived: true });
    store.toggleTag("chore");
    const raw = localStorage.getItem(KEY);
    expect(raw).not.toBeNull();
    const parsed = JSON.parse(raw!);
    expect(parsed.project).toBe("home");
    expect(parsed.showArchived).toBe(true);
    expect(parsed.tags).toEqual(["chore"]);

    const reloaded = createFilterStore();
    expect(reloaded.value.project).toBe("home");
    expect(reloaded.value.showArchived).toBe(true);
    expect(reloaded.value.tags).toEqual(["chore"]);
  });

  it("toggleTag adds and removes tags idempotently", () => {
    const store = createFilterStore();
    store.toggleTag("ml");
    store.toggleTag("llm");
    expect(store.value.tags).toEqual(["ml", "llm"]);
    store.toggleTag("ml");
    expect(store.value.tags).toEqual(["llm"]);
  });

  it("reset clears state and persists it", () => {
    const store = createFilterStore({
      project: "p",
      tags: ["t"],
      showCut: true,
      showArchived: true,
    });
    store.reset();
    expect(store.value).toEqual({
      tags: [],
      showCut: false,
      showArchived: false,
    });
    expect(JSON.parse(localStorage.getItem(KEY)!).tags).toEqual([]);
  });
});
