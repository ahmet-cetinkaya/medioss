/**
 * The saving rules of the note field in the completion dialog (0009 FR-120):
 * a close waits for a running save, and after a failed one the next close
 * leaves without the note.
 */
export function createCompletionNote(deps: {
  send: (text: string) => Promise<void>;
  onChange: (state: { saving: boolean; failed: boolean }) => void;
}) {
  let saving = false;
  let failed = false;

  function update(next: { saving: boolean; failed: boolean }) {
    ({ saving, failed } = next);
    deps.onChange(next);
  }

  /** True when nothing is left to save and the caller may leave. */
  async function save(draft: string): Promise<boolean> {
    if (saving) return false;
    const text = draft.trim();
    if (!text) return true;
    update({ saving: true, failed: false });
    try {
      await deps.send(text);
      update({ saving: false, failed: false });
      return true;
    } catch {
      update({ saving: false, failed: true });
      return false;
    }
  }

  return {
    save,
    /** True when the dialog may close now. */
    dismiss: async (draft: string) => (failed ? true : save(draft)),
    reset: () => update({ saving: false, failed: false }),
  };
}
