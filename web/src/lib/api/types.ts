export const CARD_STATUSES = [
  "Backlog",
  "Research",
  "OnDeck",
  "Active",
  "Done",
  "Cut",
] as const;

export type CardStatus = (typeof CARD_STATUSES)[number];

export interface Card {
  id: number;
  title: string;
  status: CardStatus;
  project?: string | null;
  category?: string | null;
  tags: string[];
  description: string;
  archived: boolean;
  rank: string;
  created_at: string;
  updated_at: string;
}

export interface NewCardBody {
  title: string;
  status?: CardStatus;
  project?: string | null;
  category?: string | null;
  tags?: string[];
  description?: string;
}

export interface CardPatchBody {
  title?: string;
  status?: CardStatus;
  project?: string | null;
  category?: string | null;
  tags?: string[];
  description?: string;
  archived?: boolean;
}

export type RankPlacement =
  | { to_top: true }
  | { before_id: number }
  | { after_id: number };

export interface ListCardsParams {
  status?: CardStatus[];
  project?: string;
  category?: string;
  tags?: string[];
  q?: string;
  include_cut?: boolean;
  include_archived?: boolean;
}
