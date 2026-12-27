import { afterEach, describe, expect, test } from "bun:test";

import { BatchCollector, fetchAll, fetchPage, keyById } from "./page";
import { setRequestDependenciesForTests } from "./request";

type Call = { path: string; continuation: string | null };

function serve(answer: (continuation: string | null) => Response): Call[] {
  const calls: Call[] = [];
  setRequestDependenciesForTests({
    fetch: async (path, init) => {
      const continuation = new Headers(init?.headers).get("List-Cursor");
      calls.push({ path, continuation });
      return answer(continuation);
    },
    redirectToLogin: () => false,
  });
  return calls;
}

const batch = (ids: number[], next: string | null) =>
  Response.json({ items: ids.map((id) => ({ id })), next });

afterEach(() => setRequestDependenciesForTests({}));

describe("fetchPage", () => {
  test("sends the continuation as a header and the size in the address", async () => {
    const calls = serve(() => batch([], null));

    await fetchPage("/api/items?state=completed", "abc", { limit: 12 });

    expect(calls).toEqual([
      { path: "/api/items?state=completed&limit=12", continuation: "abc" },
    ]);
  });
});

describe("fetchAll", () => {
  test("follows the list to its end and keeps a repeated item once", async () => {
    const calls = serve((continuation) =>
      continuation === null ? batch([1, 2], "b") : batch([2, 3], null),
    );

    const items = await fetchAll<{ id: number }>("/api/items");

    expect(items.map((item) => item.id)).toEqual([1, 2, 3]);
    expect(calls.map((call) => call.continuation)).toEqual([null, "b"]);
  });

  test("stops when the continuation repeats and nothing new arrives", async () => {
    const calls = serve(() => batch([1], "same"));

    expect(fetchAll("/api/items")).rejects.toThrow();
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(calls).toHaveLength(2);
  });

  test("rejects rather than returning part of a list", async () => {
    serve((continuation) =>
      continuation === null
        ? batch([1], "b")
        : new Response(null, { status: 500 }),
    );

    expect(fetchAll("/api/items")).rejects.toThrow();
  });
});

describe("BatchCollector", () => {
  test("goes on when a batch of known items points further", () => {
    const collector = new BatchCollector<{ id: number }>(keyById);
    collector.take({ items: [{ id: 1 }], next: "b" });

    expect(collector.take({ items: [{ id: 1 }], next: "c" })).toEqual([]);
    expect(collector.next).toBe("c");
  });
});
