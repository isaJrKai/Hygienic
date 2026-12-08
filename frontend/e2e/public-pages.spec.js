import { test, expect } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";

test("home, discovery and consultations render without an account", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { level: 1, name: /Care essentials/ })).toBeVisible();
  await expect(page.getByRole("navigation", { name: "Main navigation" })).toBeVisible();

  await page.goto("/discover");
  await expect(page.getByRole("heading", { level: 1, name: "Find what you need" })).toBeVisible();

  await page.goto("/consult");
  await expect(page.getByRole("heading", { level: 1, name: "Talk to a specialist" })).toBeVisible();
});

test("email sign-in is server rendered and does not expose tokens to JavaScript", async ({ page }) => {
  await page.goto("/sign-in");
  await expect(page.getByRole("heading", { level: 1, name: "Sign in" })).toBeVisible();
  await expect(page.getByLabel("Email address")).toBeVisible();
  const scripts = await page.locator("script[src]").evaluateAll((nodes) => nodes.map((node) => node.src));
  expect(scripts.every((src) => new URL(src).origin === new URL(page.url()).origin)).toBeTruthy();
  const response = await page.request.get("/sign-in");
  const headers = response.headers();
  expect(headers["content-security-policy"]).toContain("script-src 'self'");
  expect(headers["content-security-policy"]).toContain("frame-ancestors 'none'");
  expect(headers["content-security-policy"]).not.toContain("unsafe-inline");
  expect(headers["cache-control"]).toContain("no-store");
  expect(headers["x-content-type-options"]).toBe("nosniff");
  expect(headers["referrer-policy"]).toBe("strict-origin-when-cross-origin");
  expect(headers["permissions-policy"]).toContain("camera=()");
});

test("search works with a normal browser form submission", async ({ page }) => {
  await page.goto("/");
  await page.locator("#home-search").fill("soap");
  await page.locator("#home-search").locator("xpath=..").getByRole("button", { name: "Search" }).click();
  await expect(page).toHaveURL(/\/search\?q=soap/);
  await expect(page.getByRole("heading", { level: 1, name: /Results for/ })).toBeVisible();
});

test("mobile layout has no horizontal overflow", async ({ page }) => {
  await page.setViewportSize({ width: 375, height: 812 });
  await page.goto("/");
  const dimensions = await page.evaluate(() => ({
    viewport: document.documentElement.clientWidth,
    content: document.documentElement.scrollWidth,
  }));
  expect(dimensions.content).toBeLessThanOrEqual(dimensions.viewport);
});

test("home and sign-in pages have no serious accessibility violations", async ({ page }) => {
  for (const path of ["/", "/sign-in"]) {
    await page.goto(path);
    const results = await new AxeBuilder({ page }).analyze();
    expect(results.violations.filter((item) => ["critical", "serious"].includes(item.impact))).toEqual([]);
  }
});

test("help page gives real guidance instead of a placeholder", async ({ page }) => {
  await page.goto("/help");
  await expect(page.getByRole("heading", { level: 1, name: "How can we help?" })).toBeVisible();
  await expect(page.getByRole("link", { name: /Check your order status/ })).toHaveAttribute("href", "/orders");
  await expect(page.getByRole("link", { name: /Find a specialist/ })).toHaveAttribute("href", "/consult");
  await expect(page.getByText(/not emergency care/)).toBeVisible();
});

test("robots and sitemap expose public discovery without private routes", async ({ request }) => {
  const robots = await request.get("/robots.txt");
  expect(robots.ok()).toBeTruthy();
  expect(robots.headers()["content-type"]).toContain("text/plain");
  const robotsText = await robots.text();
  expect(robotsText).toContain("Disallow: /checkout");
  expect(robotsText).toContain("Disallow: /admin");
  expect(robotsText).toContain("Sitemap: ");

  const sitemap = await request.get("/sitemap.xml");
  expect(sitemap.ok()).toBeTruthy();
  expect(sitemap.headers()["content-type"]).toContain("application/xml");
  const xml = await sitemap.text();
  expect(xml).toContain("<urlset");
  expect(xml).toContain("<loc>");
  expect(xml).not.toContain("/checkout");
  expect(xml).not.toContain("/admin");
});

test("shared header search updates the canonical search URL", async ({ page }) => {
  await page.goto("/");
  await page.locator("#header-search-input").fill("soap");
  await expect(page).toHaveURL(/\/search\?q=soap/);
  await expect(page.locator("#main")).toHaveCount(1);
  await expect(page.locator("#main")).toContainText(/Results for|Search products/);
});

test("mobile quick navigation remains available without horizontal overflow", async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 720 });
  await page.goto("/");
  await expect(page.getByRole("navigation", { name: "Quick navigation" })).toBeVisible();
  const dimensions = await page.evaluate(() => ({
    viewport: document.documentElement.clientWidth,
    content: document.documentElement.scrollWidth,
  }));
  expect(dimensions.content).toBeLessThanOrEqual(dimensions.viewport);
});
