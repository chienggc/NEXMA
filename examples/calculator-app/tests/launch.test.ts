import { test, expect } from "@nexma/test";

test("app launches and displays welcome screen", async ({ device }) => {
  await device.launch("com.example.calculator");

  await expect(device.getByText("Welcome")).toBeVisible();
});

test("welcome title is accessible", async ({ device }) => {
  await device.launch("com.example.calculator");

  const title = device.getByTestId("welcome-title");
  await expect(title).toBeVisible();
  await expect(title).toBeEnabled();
});
