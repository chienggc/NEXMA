import { test, expect } from "@nexma/test";
import { loginScreen } from "../screens/login.js";

test.describe("Login flow", () => {
  test.beforeEach(async ({ device }) => {
    device.defineScreen("login", loginScreen);
    await device.launch("com.example.calculator");
  });

  test("can fill username and password fields", async ({ device }) => {
    const login = device.screen("login");

    await login.get("usernameInput").fill("alice");
    await login.get("passwordInput").fill("password123");
    await login.get("loginButton").tap();

    await expect(device.getByText("Dashboard")).toBeVisible();
  });

  test("shows error on invalid credentials", async ({ device }) => {
    const login = device.screen("login");

    await login.get("usernameInput").fill("wrong");
    await login.get("passwordInput").fill("bad");
    await login.get("loginButton").tap();

    await expect(login.get("errorMessage")).toBeVisible();
    await expect(login.get("errorMessage")).toHaveText("Invalid credentials");
  });

  test("forgot password link is visible", async ({ device }) => {
    const login = device.screen("login");

    await expect(login.get("forgotPassword")).toBeVisible();
  });
});
