import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import App from "./App";
import type { DesktopCapabilities } from "./desktop";

const capabilities: DesktopCapabilities = {
  globalShortcut: { available: true, detail: "Ctrl+Alt+B" },
  tray: { available: false, detail: "测试环境无托盘" },
  appDataDir: "/virtual/app-data",
  fallback: "通过应用启动器重新打开主窗口",
};

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
}));

beforeEach(async () => {
  const { invoke } = await import("@tauri-apps/api/core");
  vi.mocked(invoke).mockResolvedValue(capabilities);
  const testWindow = window as Window & {
    __TAURI_INTERNALS__?: { invoke: () => Promise<DesktopCapabilities> };
  };
  testWindow.__TAURI_INTERNALS__ = {
    invoke: () => Promise.resolve(capabilities),
  };
});

describe("M0 runtime status", () => {
  it("distinguishes browser preview from desktop acceptance", async () => {
    delete (window as Window & { __TAURI_INTERNALS__?: unknown })
      .__TAURI_INTERNALS__;
    render(<App />);

    expect(await screen.findByText("浏览器预览")).toBeInTheDocument();
    expect(
      screen.getByText(/快捷键、托盘和真实桌面启动必须通过 Tauri/),
    ).toBeInTheDocument();
  });

  it("shows capability errors without pretending success", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    vi.mocked(invoke).mockRejectedValueOnce(new Error("虚拟桌面错误"));
    render(<App />);

    expect(await screen.findByRole("alert")).toHaveTextContent(
      "桌面能力读取失败：虚拟桌面错误",
    );
    expect(screen.queryByText("已注册 · Ctrl+Alt+B")).not.toBeInTheDocument();
  });

  it("renders real backend capability results and refreshes on demand", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    vi.mocked(invoke).mockClear();
    render(<App />);

    expect(await screen.findByText("Tauri 桌面运行时")).toBeInTheDocument();
    expect(screen.getByText(/已注册 · Ctrl\+Alt\+B/)).toBeInTheDocument();
    expect(screen.getByText(/不可用 · 测试环境无托盘/)).toBeInTheDocument();
    expect(screen.getByText("/virtual/app-data")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "重新检查" }));
    await waitFor(() => expect(invoke).toHaveBeenCalledTimes(2));
    expect(invoke).toHaveBeenCalledWith("desktop_capabilities");
  });
});
