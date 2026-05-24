import { expect, test } from "@playwright/test";

// T046d — Destructive-delete gate (FR-035). With the gate OFF the delete
// affordance is absent; toggling it ON via /api/config makes the button
// visible and requires a type-to-confirm modal before the DELETE call.
test("destructive delete gate hides + reveals delete affordance", async ({
  page,
  request,
}) => {
  // Reset gate to OFF.
  await request.patch("/api/config", {
    data: { enable_destructive_delete: false },
  });

  const stamp = Date.now();
  const title = `del-${stamp}`;
  const created = await request.post("/api/cards", { data: { title } });
  expect(created.status()).toBe(201);
  const card = await created.json();

  await page.goto("/list");
  await page.getByTestId("filter-search").fill(title);
  await page.locator(`tr[data-card-id="${card.id}"]`).click();

  // Gate OFF → no delete button.
  await expect(page.getByTestId("detail-delete")).toHaveCount(0);

  // Flip the gate on, reload so the config store re-reads.
  await request.patch("/api/config", {
    data: { enable_destructive_delete: true },
  });
  await page.reload();
  await page.getByTestId("filter-search").fill(title);
  await page.locator(`tr[data-card-id="${card.id}"]`).click();

  await page.getByTestId("detail-delete").click();

  // Wrong title → button disabled.
  await page.getByTestId("confirm-input").fill("nope");
  await expect(page.getByTestId("confirm-delete-button")).toBeDisabled();

  // Correct title → enabled, click deletes.
  await page.getByTestId("confirm-input").fill(title);
  await expect(page.getByTestId("confirm-delete-button")).toBeEnabled();
  await page.getByTestId("confirm-delete-button").click();

  await page.reload();
  await page.getByTestId("filter-search").fill(title);
  await expect(page.locator(`tr[data-card-id="${card.id}"]`)).toHaveCount(0);

  // Restore gate to OFF for other tests.
  await request.patch("/api/config", {
    data: { enable_destructive_delete: false },
  });
});
