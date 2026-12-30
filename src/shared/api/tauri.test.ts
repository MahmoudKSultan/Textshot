import { describe, expect, it } from "vitest";
import { parseIpcError } from "./tauri";

describe("IPC error contract parsing", () => {
  it("preserves structured Rust ErrorPayload objects", () => {
    const err = {
      code: "NO_TEXT_DETECTED",
      message: "No text detected in the selected image",
      remediation: "Select clearer text",
    };
    expect(parseIpcError(err)).toEqual(err);
  });

  it("parses JSON-encoded ErrorPayload strings", () => {
    const raw = JSON.stringify({
      code: "MISSING_LANGUAGE_PACK",
      message: "Missing ara",
      remediation: "Download ara",
    });
    expect(parseIpcError(raw)).toEqual({
      code: "MISSING_LANGUAGE_PACK",
      message: "Missing ara",
      remediation: "Download ara",
    });
  });

  it("wraps plain strings and Error instances cleanly", () => {
    expect(parseIpcError("plain failure").code).toBe("UNKNOWN_ERROR");
    expect(parseIpcError(new Error("boom")).message).toBe("boom");
  });
});
