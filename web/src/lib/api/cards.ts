import type {
  Card,
  CardPatchBody,
  ListCardsParams,
  NewCardBody,
  RankPlacement,
} from "./types";

export interface CardsClient {
  list(params?: ListCardsParams): Promise<Card[]>;
  get(id: number): Promise<Card>;
  create(body: NewCardBody): Promise<Card>;
  patch(id: number, body: CardPatchBody): Promise<Card>;
  rank(id: number, placement: RankPlacement): Promise<Card>;
  archive(id: number): Promise<Card>;
  unarchive(id: number): Promise<Card>;
  delete(id: number): Promise<void>;
}

export interface FetchLike {
  (input: string, init?: RequestInit): Promise<Response>;
}

export interface ClientOptions {
  baseUrl?: string;
  fetch?: FetchLike;
}

function qs(params?: ListCardsParams): string {
  if (!params) return "";
  const sp = new URLSearchParams();
  if (params.status) {
    for (const s of params.status) sp.append("status", s);
  }
  if (params.tags) {
    for (const t of params.tags) sp.append("tags", t);
  }
  if (params.project) sp.set("project", params.project);
  if (params.category) sp.set("category", params.category);
  if (params.q) sp.set("q", params.q);
  if (params.include_cut) sp.set("include_cut", "true");
  if (params.include_archived) sp.set("include_archived", "true");
  const s = sp.toString();
  return s ? `?${s}` : "";
}

export class ApiError extends Error {
  constructor(
    message: string,
    public status: number,
    public code?: string,
    public fields?: Record<string, string>,
  ) {
    super(message);
  }
}

async function unwrap<T>(res: Response): Promise<T> {
  if (res.ok) {
    return (await res.json()) as T;
  }
  let code: string | undefined;
  let message = `HTTP ${res.status}`;
  let fields: Record<string, string> | undefined;
  try {
    const body = await res.json();
    code = body?.error?.code;
    message = body?.error?.message ?? message;
    fields = body?.error?.fields;
  } catch {
    // empty body
  }
  throw new ApiError(message, res.status, code, fields);
}

export function createCardsClient(options: ClientOptions = {}): CardsClient {
  const f = options.fetch ?? fetch;
  const base = options.baseUrl ?? "";
  return {
    async list(params) {
      const res = await f(`${base}/api/cards${qs(params)}`);
      return unwrap<Card[]>(res);
    },
    async create(body) {
      const res = await f(`${base}/api/cards`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify(body),
      });
      return unwrap<Card>(res);
    },
    async patch(id, body) {
      const res = await f(`${base}/api/cards/${id}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify(body),
      });
      return unwrap<Card>(res);
    },
    async rank(id, placement) {
      const res = await f(`${base}/api/cards/${id}/rank`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify(placement),
      });
      return unwrap<Card>(res);
    },
    async get(id) {
      const res = await f(`${base}/api/cards/${id}`);
      return unwrap<Card>(res);
    },
    async archive(id) {
      const res = await f(`${base}/api/cards/${id}/archive`, {
        method: "POST",
      });
      return unwrap<Card>(res);
    },
    async unarchive(id) {
      const res = await f(`${base}/api/cards/${id}/unarchive`, {
        method: "POST",
      });
      return unwrap<Card>(res);
    },
    async delete(id) {
      const res = await f(`${base}/api/cards/${id}`, { method: "DELETE" });
      if (res.ok) return;
      await unwrap<void>(res);
    },
  };
}

export const defaultCardsClient = createCardsClient();
