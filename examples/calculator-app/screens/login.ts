import type { ScreenDef } from "@nexma/core";

export const loginScreen: ScreenDef = {
  usernameInput: {
    testId: "username-input",
    android: { testId: "username-input" },
    ios: { testId: "username_field" },
  },
  passwordInput: {
    testId: "password-input",
    android: { testId: "password-input" },
    ios: { testId: "password_field" },
  },
  loginButton: {
    role: "button",
    name: "Sign In",
  },
  errorMessage: { testId: "error-message" },
  forgotPassword: { text: "Forgot password?" },
};
