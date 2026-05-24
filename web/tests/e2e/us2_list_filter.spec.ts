import { expect, test } from "@playwright/test";

// T033 — US2 filter & search persistence (FR-018). Seeds cards via the
// REST API, applies filters in the list view, and verifies the
// Show Cut / Show Archived toggles survive a reload.
test("list view filters cards and persists toggles across reload", async ({
  page,
  request,
}) => {
  const stamp = Date.now();
  const titles = {
    activeKept: `f-${stamp}-active`,
    archived: `f-${stamp}-arch`,
    cut: `f-${stamp}-cut`,
    other: `f-${stamp}-other`,
  };

  // Create four cards, distinguishing them by tag + status.
  const created: Record<string, number> = {};
  for (const [key, title] of Object.entries(titles)) {
    const res = await request.post("/api/cards", {
      data: {
        title,
        project: "qa",
        tags: [`stamp-${stamp}`],
      },
    });
    expect(res.status()).toBe(201);
    created[key] = (await res.json()).id;
  }

  // Archive one, cut one.
  expect(
    (
      await request.patch(`/api/cards/${created.archived}`, {
        data: { archived: true },
      })
    ).status(),
  ).toBe(200);
  expect(
    (
      await request.patch(`/api/cards/${created.cut}`, {
        data: { status: "Cut" },
      })
    ).status(),
  ).toBe(200);

  await page.goto("/list");

  // Filter to this seed batch via the search box.
  await page.getByTestId("filter-search").fill(`stamp-${stamp}`);
  // Wait for re-fetch.
  await expect(page.getByTestId("result-count")).toHaveText(/\d+/);

  // Default view excludes Cut and Archived → expect 2 visible.
  await expect(
    page.locator(`tr[data-card-id="${created.archived}"]`),
  ).toHaveCount(0);
  await expect(page.locator(`tr[data-card-id="${created.cut}"]`)).toHaveCount(
    0,
  );

  // Enable both toggles.
  await page.getByTestId("toggle-cut").check();
  await page.getByTestId("toggle-archived").check();

  await expect(page.locator(`tr[data-card-id="${created.cut}"]`)).toHaveCount(
    1,
  );
  await expect(
    page.locator(`tr[data-card-id="${created.archived}"]`),
  ).toHaveCount(1);

  // Reload — toggles must persist (FR-018).
  await page.reload();
  await expect(page.getByTestId("toggle-cut")).toBeChecked();
  await expect(page.getByTestId("toggle-archived")).toBeChecked();
});
