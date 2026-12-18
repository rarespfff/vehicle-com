import { test, expect } from "@playwright/test";

test("loads the cockpit page", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Cockpit" })).toBeVisible();
});
