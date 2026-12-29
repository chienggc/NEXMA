import { test, expect, describe } from "@nexma/test";

describe("App navigation", () => {
  test("Navigate to profile via tab bar", async ({ device }) => {
    await device.launch();

    await device.getByRole("tab", { name: "Profile" }).tap();

    await expect(device.getByTestId("profile.header")).toBeVisible();
    await expect(device.getByTestId("profile.header")).toHaveText("My Profile");
  });

  test("Navigate to settings", async ({ device }) => {
    await device.launch();

    await device.getByRole("tab", { name: "Profile" }).tap();
    await device.getByTestId("profile.settings-button").tap();

    await expect(device.getByText("Settings")).toBeVisible();
    await expect(device.getByTestId("settings.notifications-toggle")).toBeEnabled();
  });

  test("Search for items", async ({ device }) => {
    await device.launch();

    const search = device.getByPlaceholder("Search...");
    await search.tap();
    await search.fill("test query");

    await expect(device.getByTestId("search.results-count")).toBeVisible();
    await expect(device.getByTestId("search.results-count")).toContainText("results");
  });

  test("Swipe to dismiss notification", async ({ device }) => {
    await device.launch();

    const notification = device.getByTestId("notification.banner");
    await expect(notification).toBeVisible();

    await notification.swipe("left");

    await expect(notification).toBeHidden();
  });
});
