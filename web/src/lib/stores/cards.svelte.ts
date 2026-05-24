import type { Card, CardStatus } from "$lib/api/types";
import { CARD_STATUSES } from "$lib/api/types";

/** Group a flat card list by status, preserving server-supplied (status, rank) order. */
export function groupByStatus(cards: Card[]): Record<CardStatus, Card[]> {
  const out = {} as Record<CardStatus, Card[]>;
  for (const s of CARD_STATUSES) out[s] = [];
  for (const c of cards) {
    if (out[c.status]) out[c.status].push(c);
  }
  return out;
}

/** Reactive store of cards keyed by status. Uses Svelte 5 runes. */
export function createCardStore(initial: Card[] = []) {
  let cards = $state<Card[]>(initial);
  let columns = $derived(groupByStatus(cards));

  return {
    get all() {
      return cards;
    },
    get columns() {
      return columns;
    },
    set(next: Card[]) {
      cards = next;
    },
    upsert(card: Card) {
      const i = cards.findIndex((c) => c.id === card.id);
      if (i >= 0) cards[i] = card;
      else cards = [...cards, card];
    },
    remove(id: number) {
      cards = cards.filter((c) => c.id !== id);
    },
    /** Replace the cards in a single column (used by drag-and-drop). */
    setColumn(status: CardStatus, items: Card[]) {
      const others = cards.filter((c) => c.status !== status);
      cards = [...others, ...items.map((c) => ({ ...c, status }))];
    },
  };
}

export type CardStore = ReturnType<typeof createCardStore>;
