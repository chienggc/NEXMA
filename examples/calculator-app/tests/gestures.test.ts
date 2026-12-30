import { test, expect } from "@nexma/test";

test.describe("Gesture interactions", () => {
  test.beforeEach(async ({ device }) => {
    await device.launch("com.example.calculator");
  });

  test("swipe up to scroll history", async ({ device }) => {
    await device.swipe(540, 1800, 540, 400, 500);
    await expect(device.getByTestId("history-panel")).toBeVisible();
  });

  test("swipe element to dismiss", async ({ device }) => {
    const notification = device.getByTestId("notification");
    await notification.swipe("left");
    await expect(notification).toBeHidden();
  });

  test("take screenshot", async ({ device }) => {
    const data = await device.screenshot();
    expect(data.length).toBeGreaterThan(0);
  });
});
