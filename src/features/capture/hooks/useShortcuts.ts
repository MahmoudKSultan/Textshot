import { useEffect, useRef } from "react";
import type { ShortcutBindings } from "@/shared/types/ipc";

export interface ParsedShortcut {
  key: string;
  ctrl: boolean;
  shift: boolean;
  alt: boolean;
  meta: boolean;
}

export function parseShortcut(binding: string): ParsedShortcut | null {
  const parts = binding
    .split("+")
    .map((p) => p.trim())
    .filter(Boolean);
  if (parts.length < 2) return null;

  let ctrl = false;
  let shift = false;
  let alt = false;
  let meta = false;

  for (let i = 0; i < parts.length - 1; i++) {
    const mod = parts[i].toLowerCase();
    if (mod === "ctrl" || mod === "control" || mod === "commandorcontrol") ctrl = true;
    else if (mod === "shift") shift = true;
    else if (mod === "alt") alt = true;
    else if (mod === "meta" || mod === "super" || mod === "command" || mod === "cmd") meta = true;
  }

  const rawKey = parts[parts.length - 1];
  return { key: rawKey.toLowerCase(), ctrl, shift, alt, meta };
}

export function formatKeyboardEvent(e: KeyboardEvent): string | null {
  const ignored = new Set(["Control", "Shift", "Alt", "Meta", "CapsLock", "Tab"]);
  if (ignored.has(e.key)) return null;
  if (!e.ctrlKey && !e.altKey && !e.metaKey) return null;

  const parts: string[] = [];
  if (e.ctrlKey) parts.push("Ctrl");
  if (e.shiftKey) parts.push("Shift");
  if (e.altKey) parts.push("Alt");
  if (e.metaKey) parts.push("Super");

  // Use e.code for digit keys so Shift+2 records "2" instead of "@"
  let keyLabel = e.key;
  if (e.code.startsWith("Digit")) {
    keyLabel = e.code.slice(5);
  } else if (e.code.startsWith("Key")) {
    keyLabel = e.code.slice(3).toUpperCase();
  } else if (e.key === " ") {
    keyLabel = "Space";
  } else if (e.key.length === 1) {
    keyLabel = e.key.toUpperCase();
  }

  parts.push(keyLabel);
  return parts.join("+");
}

export function matchesShortcut(e: KeyboardEvent, binding: string): boolean {
  const parsed = parseShortcut(binding);
  if (!parsed) return false;

  const eventKey = e.code.startsWith("Digit")
    ? e.code.slice(5).toLowerCase()
    : e.code.startsWith("Key")
      ? e.code.slice(3).toLowerCase()
      : e.key.toLowerCase();

  return (
    eventKey === parsed.key &&
    e.ctrlKey === parsed.ctrl &&
    e.shiftKey === parsed.shift &&
    e.altKey === parsed.alt &&
    e.metaKey === parsed.meta
  );
}

/**
 * Registers active in-app keyboard shortcuts driven by authoritative backend `ShortcutBindings`.
 * Automatically pauses while a shortcut recorder is active (fixes TS-004 and TS-028).
 */
export function useInAppShortcuts(
  bindings: ShortcutBindings,
  paused: boolean,
  handlers: {
    onCapture: () => void;
    onCaptureCode: () => void;
    onCaptureClipboard: () => void;
    onToggleSettings: () => void;
  },
) {
  const handlersRef = useRef(handlers);
  handlersRef.current = handlers;

  const bindingsRef = useRef(bindings);
  bindingsRef.current = bindings;

  useEffect(() => {
    if (paused) return;

    const onKeyDown = (e: KeyboardEvent) => {
      const b = bindingsRef.current;
      if (matchesShortcut(e, b.toggle_settings)) {
        e.preventDefault();
        e.stopPropagation();
        handlersRef.current.onToggleSettings();
        return;
      }
      if (matchesShortcut(e, b.capture_code)) {
        e.preventDefault();
        e.stopPropagation();
        handlersRef.current.onCaptureCode();
        return;
      }
      if (matchesShortcut(e, b.capture_clipboard)) {
        e.preventDefault();
        e.stopPropagation();
        handlersRef.current.onCaptureClipboard();
        return;
      }
      if (matchesShortcut(e, b.capture)) {
        e.preventDefault();
        e.stopPropagation();
        handlersRef.current.onCapture();
      }
    };

    document.addEventListener("keydown", onKeyDown, true);
    return () => document.removeEventListener("keydown", onKeyDown, true);
  }, [paused]);
}
