import { describe, expect, test } from "bun:test";
import { createCompletionNote } from "./completion-note";

function setup() {
  const sent: string[] = [];
  let settle = { ok: () => {}, fail: () => {} };
  let state = { saving: false, failed: false };
  const note = createCompletionNote({
    send: (text) => {
      sent.push(text);
      return new Promise<void>((resolve, reject) => {
        settle = { ok: resolve, fail: () => reject(new Error("refused")) };
      });
    },
    onChange: (next) => (state = next),
  });
  return {
    note,
    sent,
    state: () => state,
    ok: () => settle.ok(),
    fail: () => settle.fail(),
  };
}

describe("completion note", () => {
  test("an empty field closes without saving", async () => {
    const { note, sent } = setup();
    expect(await note.dismiss("  ")).toBe(true);
    expect(sent).toEqual([]);
  });

  test("a second close during a save waits for its result", async () => {
    const { note, sent, state, fail } = setup();
    const first = note.dismiss(" a thought ");
    expect(state()).toEqual({ saving: true, failed: false });
    expect(await note.dismiss("a thought")).toBe(false);
    fail();
    expect(await first).toBe(false);
    expect(state()).toEqual({ saving: false, failed: true });
    expect(sent).toEqual(["a thought"]);
  });

  test("a close after a failed save leaves without sending again", async () => {
    const { note, sent, fail } = setup();
    const first = note.save("a thought");
    fail();
    await first;
    expect(await note.dismiss("a thought")).toBe(true);
    expect(sent).toHaveLength(1);
  });

  test("saving again after a failure can succeed", async () => {
    const { note, state, ok, fail } = setup();
    const first = note.save("a thought");
    fail();
    await first;
    const second = note.save("a thought");
    ok();
    expect(await second).toBe(true);
    expect(state()).toEqual({ saving: false, failed: false });
  });

  test("reset forgets an earlier failure", async () => {
    const { note, sent, fail } = setup();
    const first = note.save("old");
    fail();
    await first;
    note.reset();
    void note.dismiss("new");
    expect(sent).toEqual(["old", "new"]);
  });
});
