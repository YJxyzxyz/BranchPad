import { invoke } from "@tauri-apps/api/core";

export type Capability = {
  available: boolean;
  detail: string;
};

export type DesktopCapabilities = {
  globalShortcut: Capability;
  tray: Capability;
  appDataDir: string;
  fallback: string;
};

export function isDesktopRuntime() {
  return "__TAURI_INTERNALS__" in window;
}

export async function readDesktopCapabilities() {
  if (!isDesktopRuntime()) {
    return null;
  }

  return invoke<DesktopCapabilities>("desktop_capabilities");
}
