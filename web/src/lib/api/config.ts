import { ApiError } from "./cards";

export interface Config {
  enable_destructive_delete: boolean;
}

export interface FetchLike {
  (input: string, init?: RequestInit): Promise<Response>;
}

export interface ConfigClient {
  get(): Promise<Config>;
  set(patch: Partial<Config>): Promise<Config>;
}

export interface ClientOptions {
  baseUrl?: string;
  fetch?: FetchLike;
}

async function unwrap<T>(res: Response): Promise<T> {
  if (res.ok) return (await res.json()) as T;
  let code: string | undefined;
  let message = `HTTP ${res.status}`;
  try {
    const body = await res.json();
    code = body?.error?.code;
    message = body?.error?.message ?? message;
  } catch {
    // empty body
  }
  throw new ApiError(message, res.status, code);
}

export function createConfigClient(options: ClientOptions = {}): ConfigClient {
  const f = options.fetch ?? fetch;
  const base = options.baseUrl ?? "";
  return {
    async get() {
      return unwrap<Config>(await f(`${base}/api/config`));
    },
    async set(patch) {
      const res = await f(`${base}/api/config`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify(patch),
      });
      return unwrap<Config>(res);
    },
  };
}

export const defaultConfigClient = createConfigClient();
