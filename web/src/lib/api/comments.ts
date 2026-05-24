import { ApiError } from "./cards";

export interface Comment {
  id: number;
  card_id: number;
  body: string;
  created_at: string;
  updated_at: string;
}

export interface FetchLike {
  (input: string, init?: RequestInit): Promise<Response>;
}

export interface CommentsClient {
  list(cardId: number): Promise<Comment[]>;
  create(cardId: number, body: string): Promise<Comment>;
  update(commentId: number, body: string): Promise<Comment>;
  delete(commentId: number): Promise<void>;
}

export interface ClientOptions {
  baseUrl?: string;
  fetch?: FetchLike;
}

async function unwrap<T>(res: Response): Promise<T> {
  if (res.ok) return (await res.json()) as T;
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

export function createCommentsClient(
  options: ClientOptions = {},
): CommentsClient {
  const f = options.fetch ?? fetch;
  const base = options.baseUrl ?? "";
  return {
    async list(cardId) {
      return unwrap<Comment[]>(await f(`${base}/api/cards/${cardId}/comments`));
    },
    async create(cardId, body) {
      const res = await f(`${base}/api/cards/${cardId}/comments`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ body }),
      });
      return unwrap<Comment>(res);
    },
    async update(commentId, body) {
      const res = await f(`${base}/api/comments/${commentId}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ body }),
      });
      return unwrap<Comment>(res);
    },
    async delete(commentId) {
      const res = await f(`${base}/api/comments/${commentId}`, {
        method: "DELETE",
      });
      if (res.ok) return;
      await unwrap<void>(res);
    },
  };
}

export const defaultCommentsClient = createCommentsClient();
