import { describe, it, expect, vi } from "vitest";
import { createCardsClient, ApiError } from "./cards";
import type { Card } from "./types";

const sampleCard: Card = {
  id: 1,
  title: "demo",
  status: "Backlog",
  tags: [],
  description: "",
  archived: false,
  rank: "-1",
  created_at: "2025-01-01T00:00:00Z",
  updated_at: "2025-01-01T00:00:00Z",
};

function mockFetch(handler: (input: string, init?: RequestInit) => Response) {
  return vi.fn(async (input: string, init?: RequestInit) =>
    handler(input, init),
  );
}

describe("cardsClient", () => {
  it("serializes list params with repeated status + tags keys", async () => {
    const calls: string[] = [];
    const client = createCardsClient({
      fetch: mockFetch((url) => {
        calls.push(url);
        return new Response("[]", { status: 200 });
      }),
    });
    await client.list({
      status: ["Backlog", "Active"],
      tags: ["ml", "llm"],
      project: "research",
      q: "foo",
      include_cut: true,
    });
    expect(calls[0]).toBe(
      "/api/cards?status=Backlog&status=Active&tags=ml&tags=llm&project=research&q=foo&include_cut=true",
    );
  });

  it("parses error envelope into ApiError", async () => {
    const client = createCardsClient({
      fetch: mockFetch(
        () =>
          new Response(
            JSON.stringify({
              error: {
                code: "validation_error",
                message: "bad title",
                fields: { title: "x" },
              },
            }),
            { status: 400, headers: { "content-type": "application/json" } },
          ),
      ),
    });
    await expect(client.create({ title: "" })).rejects.toMatchObject({
      status: 400,
      code: "validation_error",
      fields: { title: "x" },
    });
    await expect(client.create({ title: "" })).rejects.toBeInstanceOf(ApiError);
  });

  it("POSTs JSON to /api/cards on create", async () => {
    const captured: { url: string; init?: RequestInit }[] = [];
    const client = createCardsClient({
      fetch: mockFetch((url, init) => {
        captured.push({ url, init });
        return new Response(JSON.stringify(sampleCard), {
          status: 201,
          headers: { "content-type": "application/json" },
        });
      }),
    });
    const card = await client.create({ title: "demo" });
    expect(captured[0].url).toBe("/api/cards");
    expect(captured[0].init?.method).toBe("POST");
    expect(JSON.parse(captured[0].init?.body as string)).toEqual({
      title: "demo",
    });
    expect(card.id).toBe(1);
  });

  it("POSTs rank placements to /rank", async () => {
    let body: string | undefined;
    const client = createCardsClient({
      fetch: mockFetch((_url, init) => {
        body = init?.body as string;
        return new Response(JSON.stringify(sampleCard), { status: 200 });
      }),
    });
    await client.rank(1, { to_top: true });
    expect(JSON.parse(body!)).toEqual({ to_top: true });
    await client.rank(1, { before_id: 42 });
    expect(JSON.parse(body!)).toEqual({ before_id: 42 });
  });
});
