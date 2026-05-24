import { expect, test } from "@playwright/test";

// T046 — US3 edit + comment + archive end-to-end.
// Creates a card via REST, then through the UI: edits its title and
// description, posts a comment, archives it, and verifies persistence.
test("edit, comment on, and archive a card", async ({ page, request }) => {
  const stamp = Date.now();
  const original = `edit-${stamp}`;
  const renamed = `edit-${stamp}-renamed`;

  const created = await request.post("/api/cards", {
    data: { title: original, project: "qa" },
  });
  expect(created.status()).toBe(201);
  const card = await created.json();

  await page.goto("/list");
  await page.getByTestId("filter-search").fill(original);
  await page.locator(`tr[data-card-id="${card.id}"]`).click();

  // Edit title and description.
  await page.getByTestId("detail-title-input").fill(renamed);
  await page.getByTestId("detail-description").fill("# heading\n\nbody");
  await page.getByTestId("detail-save").click();

  // Post a comment.
  await page.getByTestId("comment-new-textarea").fill("first note");
  await page.getByTestId("comment-submit").click();
  await expect(page.getByTestId("comment-list")).toContainText("first note");

  // Archive.
  await page.getByTestId("detail-archive").click();

  // Reload — the rename + archived flag persist.
  await page.reload();
  await page.getByTestId("toggle-archived").check();
  await page.getByTestId("filter-search").fill(renamed);
  await expect(page.locator(`tr[data-card-id="${card.id}"]`)).toContainText(
    renamed,
  );
  await expect(page.locator(`tr[data-card-id="${card.id}"]`)).toContainText(
    "archived",
  );
});
