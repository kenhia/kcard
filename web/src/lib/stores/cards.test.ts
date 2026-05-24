import { describe, it, expect } from "vitest";
import { groupByStatus } from "./cards.svelte";
import type { Card } from "$lib/api/types";

function mk(id: number, status: Card["status"], title = `card-${id}`): Card {
  return {
    id,
    title,
    status,
    tags: [],
    description: "",
    archived: false,
    rank: `-${id}`,
    created_at: "2025-01-01T00:00:00Z",
    updated_at: "2025-01-01T00:00:00Z",
  };
}

describe("groupByStatus", () => {
  it("returns all six status buckets even when empty", () => {
    const cols = groupByStatus([]);
    expect(Object.keys(cols)).toEqual([
      "Backlog",
      "Research",
      "OnDeck",
      "Active",
      "Done",
      "Cut",
    ]);
    for (const list of Object.values(cols)) expect(list).toEqual([]);
  });

  it("groups cards by status preserving input order", () => {
    const cards = [
      mk(1, "Backlog"),
      mk(2, "Active"),
      mk(3, "Backlog"),
      mk(4, "Done"),
    ];
    const cols = groupByStatus(cards);
    expect(cols.Backlog.map((c) => c.id)).toEqual([1, 3]);
    expect(cols.Active.map((c) => c.id)).toEqual([2]);
    expect(cols.Done.map((c) => c.id)).toEqual([4]);
    expect(cols.Cut).toEqual([]);
  });
});
