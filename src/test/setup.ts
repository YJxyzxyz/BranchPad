import "@testing-library/jest-dom/vitest";
import { cleanup } from "@testing-library/react";
import { afterEach } from "vitest";

afterEach(() => {
  cleanup();
  const testWindow = window as Window & { __TAURI_INTERNALS__?: unknown };
  delete testWindow.__TAURI_INTERNALS__;
});
