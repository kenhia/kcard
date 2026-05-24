import { expect, test } from "@playwright/test";

// T022a — Intra-column rank reorder (FR-033). Creates three cards in
// Backlog, then uses the rank API to move the youngest to the top and
// verifies persistence after reload.
test("intra-column reorder persists across reload", async ({
  page,
  request,
}) => {
  const stamp = Date.now();
  const titles = [`io-${stamp}-a`, `io-${stamp}-b`, `io-${stamp}-c`];
  const ids: number[] = [];

  for (const t of titles) {
    const res = await request.post("/api/cards", { data: { title: t } });
    expect(res.status()).toBe(201);
    const body = await res.json();
    ids.push(body.id);
  }

  // Move "c" (the newest, currently at the top by default) to be after "a".
  const [aId] = ids;
  const cId = ids[ids.length - 1];
  const res = await request.post(`/api/cards/${cId}/rank`, {
    data: { after_id: aId },
  });
  expect(res.status()).toBe(200);

  await page.goto("/");

  const backlog = page.locator('section[data-status="Backlog"] [data-card-id]');
  const ordered = await backlog.allTextContents();
  const slice = ordered
    .map((s) => s.trim())
    .filter((s) => s.includes(`io-${stamp}-`));
  expect(slice.length).toBeGreaterThanOrEqual(3);
  expect(slice.indexOf(titles[0])).toBeLessThan(slice.indexOf(titles[2]));
});
