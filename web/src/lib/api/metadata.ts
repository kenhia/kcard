import { ApiError } from "./cards";

export interface FetchLike {
  (input: string, init?: RequestInit): Promise<Response>;
}

export interface MetadataClient {
  projects(): Promise<string[]>;
  categories(): Promise<string[]>;
  tags(): Promise<string[]>;
}

export interface ClientOptions {
  baseUrl?: string;
  fetch?: FetchLike;
}

async function unwrap(res: Response): Promise<string[]> {
  if (res.ok) return (await res.json()) as string[];
  let code: string | undefined;
  let message = `HTTP ${res.status}`;
  try {
    const body = await res.json();
    code = body?.error?.code;
    message = body?.error?.message ?? message;
  } catch {
    // empty
  }
  throw new ApiError(message, res.status, code);
}

export function createMetadataClient(
  options: ClientOptions = {},
): MetadataClient {
  const f = options.fetch ?? fetch;
  const base = options.baseUrl ?? "";
  return {
    async projects() {
      return unwrap(await f(`${base}/api/projects`));
    },
    async categories() {
      return unwrap(await f(`${base}/api/categories`));
    },
    async tags() {
      return unwrap(await f(`${base}/api/tags`));
    },
  };
}

export const defaultMetadataClient = createMetadataClient();
