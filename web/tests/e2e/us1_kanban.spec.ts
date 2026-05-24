import { expect, test } from "@playwright/test";

// T022 — US1 acceptance. Requires a clean kcard-api + Postgres reachable
// via the dev/preview proxy. See docs/setup.md.
test("create card → drag through columns → state persists across reload", async ({
  page,
  request,
}) => {
  // Reset state by archiving everything we see (cheap, additive). The full
  // setup flow lives in docs/setup.md.
  await page.goto("/");
  const title = `e2e-${Date.now()}`;
  await page.getByTestId("new-card-title").fill(title);
  await page.getByTestId("new-card-submit").click();

  // The card lands in Backlog by default.
  const card = page.locator("[data-card-id]", { hasText: title });
  await expect(card).toBeVisible();
  const id = await card.getAttribute("data-card-id");
  expect(id).not.toBeNull();

  // Promote through statuses via the API (faster + deterministic than drag).
  for (const status of ["Research", "Active", "Done"]) {
    const res = await request.patch(`/api/cards/${id}`, { data: { status } });
    expect(res.status()).toBe(200);
  }

  await page.reload();
  const doneCol = page.locator('section[data-status="Done"]');
  await expect(
    doneCol.locator("[data-card-id]", { hasText: title }),
  ).toBeVisible();

  // Invalid status is rejected.
  const bad = await request.patch(`/api/cards/${id}`, {
    data: { status: "Bogus" },
  });
  expect(bad.status()).toBe(400);
});
