import { test, expect } from "@nexma/test";

test("Customer login", async ({ device }) => {
  await device.launch();

  const login = device.defineScreen("Login", {
    username: { role: "textbox", name: "Username" },
    password: { role: "textbox", name: "Password" },
    submit: { testId: "login.submit" },
  });

  await login.get("username").fill("john");
  await login.get("password").fill("secret");
  await login.get("submit").tap();

  await expect(device.getByText("Welcome")).toBeVisible();
});

test("Login with wrong password shows error", async ({ device }) => {
  await device.launch();

  const login = device.defineScreen("Login", {
    username: { role: "textbox", name: "Username" },
    password: { role: "textbox", name: "Password" },
    submit: { testId: "login.submit" },
  });

  await login.get("username").fill("john");
  await login.get("password").fill("wrong-password");
  await login.get("submit").tap();

  await expect(device.getByText("Invalid credentials")).toBeVisible();
  await expect(device.getByText("Welcome")).toBeHidden();
});
