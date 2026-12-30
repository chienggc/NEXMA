import { test, expect } from "@nexma/test";
import { calculatorScreen } from "../screens/calculator.js";

test.describe("Calculator operations", () => {
  test.beforeEach(async ({ device }) => {
    device.defineScreen("calc", calculatorScreen);
    await device.launch("com.example.calculator");
  });

  test("displays zero on launch", async ({ device }) => {
    const calc = device.screen("calc");
    await expect(calc.get("display")).toHaveText("0");
  });

  test("adds two numbers", async ({ device }) => {
    const calc = device.screen("calc");

    await calc.get("btn2").tap();
    await calc.get("btnAdd").tap();
    await calc.get("btn3").tap();
    await calc.get("btnEquals").tap();

    await expect(calc.get("display")).toHaveText("5");
  });

  test("handles decimal numbers", async ({ device }) => {
    const calc = device.screen("calc");

    await calc.get("btn1").tap();
    await calc.get("btnDecimal").tap();
    await calc.get("btn5").tap();
    await calc.get("btnMultiply").tap();
    await calc.get("btn2").tap();
    await calc.get("btnEquals").tap();

    await expect(calc.get("display")).toHaveText("3");
  });

  test("clear resets display", async ({ device }) => {
    const calc = device.screen("calc");

    await calc.get("btn9").tap();
    await calc.get("btn9").tap();
    await calc.get("btn9").tap();
    await calc.get("btnClear").tap();

    await expect(calc.get("display")).toHaveText("0");
  });
});
