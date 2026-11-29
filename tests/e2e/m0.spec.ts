import { expect, test } from "@playwright/test";

test("M0 browser smoke keeps desktop claims explicit", async ({ page }) => {
  const networkRequests: string[] = [];
  page.on("request", (request) => networkRequests.push(request.url()));

  await page.goto("/");

  await expect(
    page.getByRole("heading", {
      name: "每个 Git 分支，都有自己的工作抽屉。",
    }),
  ).toBeVisible();
  await expect(page.getByText("浏览器预览", { exact: true })).toBeVisible();
  await expect(page.getByText(/真实桌面启动必须通过 Tauri/)).toBeVisible();
  await expect(page.getByRole("button", { name: "重新检查" })).toBeEnabled();
  await expect(page.getByText("Tauri 桌面运行时")).toHaveCount(0);

  expect(
    networkRequests.every((url) =>
      ["http://127.0.0.1:1420", "ws://127.0.0.1:1420"].some((origin) =>
        url.startsWith(origin),
      ),
    ),
  ).toBe(true);
});
