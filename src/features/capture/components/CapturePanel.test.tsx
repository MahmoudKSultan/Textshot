import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { AppSnapshot, CaptureOutcome, ErrorPayload } from "@/shared/types/ipc";

// Capture registered Tauri event listeners so tests can simulate real Rust background tray events!
const eventListeners = new Map<string, Array<(event: { payload: unknown }) => void>>();
const mockInvoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => mockInvoke(...args),
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn((eventName: string, handler: (event: { payload: unknown }) => void) => {
    const list = eventListeners.get(eventName) ?? [];
    list.push(handler);
    eventListeners.set(eventName, list);
    return Promise.resolve(() => {
      const cur = eventListeners.get(eventName) ?? [];
      eventListeners.set(
        eventName,
        cur.filter((h) => h !== handler),
      );
    });
  }),
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: vi.fn().mockResolvedValue(null),
}));

import { CapturePanel } from "./CapturePanel";

function baseSnapshot(overrides?: Partial<AppSnapshot>): AppSnapshot {
  return {
    settings: {
      schema_version: 2,
      ocr_language: "auto",
      extraction_mode: "auto",
      ocr_engine: "auto",
      auto_copy: true,
      additive_mode: false,
      show_confidence: true,
      save_screenshot: false,
      hide_window_on_capture: true,
      open_window_after_capture: false,
      close_to_tray: true,
      low_memory_background: true,
      start_hidden: false,
      launch_at_startup: false,
      notify_on_capture: true,
      notify_include_preview: false,
      strip_bidi_controls: true,
      history_enabled: false,
      history_max_items: 25,
      history_retention_days: 7,
      theme: "system",
      shortcuts: {
        capture: "Ctrl+Shift+2",
        capture_code: "Ctrl+Shift+3",
        capture_clipboard: "Ctrl+Shift+4",
        toggle_settings: "Ctrl+,",
      },
      gnome_shortcut_consent: false,
      onboarding_completed: false,
    },
    last_result: null,
    last_error: null,
    is_capturing: false,
    shortcut_status: {
      tier: "gnome_custom_keybinding",
      active: false,
      needs_user_consent: true,
      registered_capture: null,
      registered_capture_code: null,
      message: "Enable GNOME shortcut",
      manual_cli_command: "/usr/bin/textshot --capture",
    },
    platform: {
      os: "linux",
      display_server: "wayland",
      desktop_environment: "ubuntu:GNOME",
      app_version: "0.2.0",
      tray_supported: true,
      screen_permission_granted: true,
      default_engine: "tesseract",
      available_engines: ["tesseract"],
    },
    available_languages: [
      { code: "eng", name: "English", native_name: "English", installed: true, is_best_model: true, rtl: false },
      { code: "ara", name: "Arabic", native_name: "العربية", installed: true, is_best_model: false, rtl: true },
    ],
    history: [],
    ...overrides,
  };
}

describe("CapturePanel — core regressions & UX", () => {
  beforeEach(() => {
    eventListeners.clear();
    mockInvoke.mockReset();
    mockInvoke.mockImplementation((cmd: string, args?: Record<string, unknown>) => {
      if (cmd === "get_snapshot") return Promise.resolve(baseSnapshot());
      if (cmd === "get_model_catalog") return Promise.resolve([]);
      if (cmd === "update_settings") return Promise.resolve(args?.settings);
      if (cmd === "copy_text") return Promise.resolve(undefined);
      if (cmd === "capture_screen") {
        const out: CaptureOutcome = {
          text: "pub fn hello() {\n    println!(\"hi\");\n}",
          confidence: 97,
          language_used: "eng",
          engine_id: "tesseract",
          mode: "code",
          source: "interactive",
          copied_to_clipboard: true,
          appended_to_clipboard: false,
          saved_screenshot_path: null,
          timestamp: "09:15:00",
          char_count: 38,
          word_count: 5,
          total_ms: 195,
        };
        return Promise.resolve(out);
      }
      return Promise.resolve(null);
    });
  });

  it("rehydrates latest background OCR result on mount (TS-018)", async () => {
    mockInvoke.mockImplementation((cmd: string) => {
      if (cmd === "get_snapshot") {
        return Promise.resolve(
          baseSnapshot({
            last_result: {
              text: "مرحبا بكم في TextShot",
              confidence: 94,
              language_used: "eng+ara",
              engine_id: "tesseract",
              mode: "auto",
              source: "interactive",
              copied_to_clipboard: true,
              appended_to_clipboard: false,
              saved_screenshot_path: null,
              timestamp: "09:10:00",
              char_count: 21,
              word_count: 4,
              total_ms: 220,
            },
          }),
        );
      }
      return Promise.resolve([]);
    });

    render(<CapturePanel />);
    const editor = await screen.findByLabelText("Extracted text editor");
    expect(editor).toHaveValue("مرحبا بكم في TextShot");
    expect(editor).toHaveAttribute("dir", "auto");
  });

  it("updates UI when background Tray/Global shortcut emits ocr-result (TS-003)", async () => {
    render(<CapturePanel />);
    await screen.findByText(/Enable Background Global Shortcut/i);

    const payload: CaptureOutcome = {
      text: "Captured silently from tray",
      confidence: 95,
      language_used: "eng",
      engine_id: "tesseract",
      mode: "auto",
      source: "interactive",
      copied_to_clipboard: true,
      appended_to_clipboard: false,
      saved_screenshot_path: null,
      timestamp: "09:20:00",
      char_count: 27,
      word_count: 4,
      total_ms: 180,
    };

    act(() => {
      for (const h of eventListeners.get("ocr-result") ?? []) {
        h({ payload });
      }
    });

    const editor = await screen.findByLabelText("Extracted text editor");
    expect(editor).toHaveValue("Captured silently from tray");
  });

  it("handles Ctrl+, to toggle Settings view (TS-004)", async () => {
    render(<CapturePanel />);
    await screen.findByText("v0.2.0");

    fireEvent.keyDown(document, { key: ",", code: "Comma", ctrlKey: true });
    expect(await screen.findByRole("heading", { name: "Settings" })).toBeInTheDocument();

    fireEvent.keyDown(document, { key: ",", code: "Comma", ctrlKey: true });
    await waitFor(() => {
      expect(screen.queryByRole("heading", { name: "Settings" })).not.toBeInTheDocument();
    });
  });

  it("displays actionable error for NO_TEXT_DETECTED instead of silent idle state (TS-016)", async () => {
    render(<CapturePanel />);
    await screen.findByText("v0.2.0");

    const err: ErrorPayload = {
      code: "NO_TEXT_DETECTED",
      message: "No text detected in the selected image",
      remediation: "Select clearer text",
    };
    act(() => {
      for (const h of eventListeners.get("ocr-error") ?? []) {
        h({ payload: err });
      }
    });

    expect(await screen.findByRole("alert")).toHaveTextContent("No text detected");
    expect(screen.getByText("Select clearer text")).toBeInTheDocument();
  });

  it("persists settings via update_settings IPC when toggling Auto-copy (TS-008)", async () => {
    const user = userEvent.setup();
    render(<CapturePanel />);
    await screen.findByText("v0.2.0");

    await user.click(screen.getByLabelText("Open settings"));
    const toggle = await screen.findByRole("switch", { name: /Auto-copy to clipboard/i });
    await user.click(toggle);

    await waitFor(() => {
      expect(mockInvoke).toHaveBeenCalledWith(
        "update_settings",
        expect.objectContaining({
          settings: expect.objectContaining({ auto_copy: false }),
        }),
      );
    });
  });

  it("allows explicit Copy button click when text is shown (TS-023)", async () => {
    const user = userEvent.setup();
    render(<CapturePanel />);
    await screen.findByText("v0.2.0");

    await user.click(screen.getByLabelText("Capture screen region and run OCR"));
    await screen.findByLabelText("Extracted text editor");

    await user.click(screen.getByLabelText("Copy extracted text"));
    expect(mockInvoke).toHaveBeenCalledWith("copy_text", {
      text: "pub fn hello() {\n    println!(\"hi\");\n}",
    });
    expect(await screen.findByText("Copied!")).toBeInTheDocument();
  });

  it("triggers clipboard image OCR when pressing Ctrl+V on workspace", async () => {
    mockInvoke.mockImplementation((cmd: string) => {
      if (cmd === "get_snapshot") return Promise.resolve(baseSnapshot());
      if (cmd === "get_model_catalog") return Promise.resolve([]);
      if (cmd === "capture_clipboard_image") {
        return Promise.resolve({
          text: "Pasted screenshot text",
          confidence: 96,
          language_used: "eng",
          engine_id: "tesseract",
          mode: "auto",
          source: "clipboard_image",
          copied_to_clipboard: true,
          appended_to_clipboard: false,
          saved_screenshot_path: null,
          timestamp: "09:42:00",
          char_count: 22,
          word_count: 3,
          total_ms: 140,
        });
      }
      return Promise.resolve(null);
    });

    render(<CapturePanel />);
    await screen.findByText("v0.2.0");

    fireEvent.keyDown(document, { key: "v", code: "KeyV", ctrlKey: true });
    const editor = await screen.findByLabelText("Extracted text editor");
    expect(editor).toHaveValue("Pasted screenshot text");
    expect(mockInvoke).toHaveBeenCalledWith("capture_clipboard_image", {
      language: "auto",
      mode: "auto",
    });
  });

  it("returns to main workspace when show-workspace event fires from notification or auto-open", async () => {
    const user = userEvent.setup();
    render(<CapturePanel />);
    await screen.findByText("v0.2.0");

    await user.click(screen.getByLabelText("Open settings"));
    expect(await screen.findByRole("heading", { name: "Settings" })).toBeInTheDocument();

    act(() => {
      for (const h of eventListeners.get("show-workspace") ?? []) {
        h({ payload: {} });
      }
    });

    await waitFor(() => {
      expect(screen.queryByRole("heading", { name: "Settings" })).not.toBeInTheDocument();
    });
    expect(screen.getByLabelText("Capture screen region and run OCR")).toBeInTheDocument();
  });
});
