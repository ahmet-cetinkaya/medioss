import { afterEach, describe, expect, test } from "bun:test";

import { setRequestDependenciesForTests } from "../api/request";

// `bun test` does not compile Svelte modules, so the rune is an identity here.
(globalThis as Record<string, unknown>).$state = (value: unknown) => value;
const { PagedList } = await import("./paged-list.svelte");

type Item = { id: number };
type Call = { path: string; continuation: string | null };

function serve(answer: (call: Call) => Response | Promise<Response>): Call[] {
  const calls: Call[] = [];
  setRequestDependenciesForTests({
    fetch: async (path, init) => {
      const continuation = new Headers(init?.headers).get("List-Cursor");
      const call = { path, continuation };
      calls.push(call);
      return answer(call);
    },
    redirectToLogin: () => false,
  });
  return calls;
}

const batch = (ids: number[], next: string | null) =>
  Response.json({ items: ids.map((id) => ({ id })), next });
const ids = (list: { items: Item[] }) => list.items.map((item) => item.id);
const twoBatches = ({ continuation }: Call) =>
  continuation === null ? batch([1, 2], "b") : batch([2, 3], null);

afterEach(() => setRequestDependenciesForTests({}));

describe("PagedList", () => {
  test("asks once per batch and shows a repeated item once", async () => {
    const calls = serve(twoBatches);
    const list = new PagedList<Item>();

    await list.start("/api/items");
    const running = list.loadMore();
    expect(await list.loadMore()).toBeNull();

    expect(await running).toBe(1);
    expect(ids(list)).toEqual([1, 2, 3]);
    expect(list.next).toBeNull();
    expect(await list.loadMore()).toBeNull();
    expect(calls).toHaveLength(2);
  });

  test("a failed reload is what Try again repeats", async () => {
    let failing = false;
    serve((call) =>
      failing ? new Response(null, { status: 500 }) : twoBatches(call),
    );
    const list = new PagedList<Item>();
    await list.start("/api/items");
    await list.loadMore();

    failing = true;
    await list.reload();
    expect(list.failure).not.toBeNull();
    expect(ids(list)).toEqual([1, 2, 3]);

    failing = false;
    await list.loadMore();
    expect(list.failure).toBeNull();
    expect(ids(list)).toEqual([1, 2, 3]);
  });

  test("drops the late answer of an earlier choice", async () => {
    let releaseOld = () => {};
    serve(({ path }) => {
      if (path !== "/api/old") return batch([9], null);
      return new Promise((resolve) => {
        releaseOld = () => resolve(batch([1], "b"));
      });
    });
    const list = new PagedList<Item>();

    const old = list.start("/api/old");
    await list.start("/api/new");
    releaseOld();
    await old;

    expect(ids(list)).toEqual([9]);
    expect(list.next).toBeNull();
    expect(list.loading).toBe(false);
  });

  test("keeps the loaded part after a failure and retries the same batch", async () => {
    let failing = true;
    const calls = serve((call) => {
      if (call.continuation === "b" && failing)
        return new Response(null, { status: 500 });
      return twoBatches(call);
    });
    const list = new PagedList<Item>();
    await list.start("/api/items");

    await list.loadMore();
    expect(list.failure).not.toBeNull();
    expect(list.status).toBe("ready");
    expect(ids(list)).toEqual([1, 2]);

    failing = false;
    await list.loadMore();
    expect(list.failure).toBeNull();
    expect(ids(list)).toEqual([1, 2, 3]);
    expect(calls.map((call) => call.continuation)).toEqual([null, "b", "b"]);
  });

  test("reports a failed first batch and an empty list", async () => {
    serve(({ path }) =>
      path === "/api/broken"
        ? new Response(null, { status: 500 })
        : batch([], null),
    );
    const list = new PagedList<Item>();

    await list.start("/api/broken");
    expect(list.status).toBe("error");

    await list.start("/api/items");
    expect(list.status).toBe("empty");
  });

  test("shows an error instead of asking for ever", async () => {
    const calls = serve(() => batch([1], "same"));
    const list = new PagedList<Item>();
    await list.start("/api/items");

    await list.loadMore();

    expect(list.failure).not.toBeNull();
    expect(calls).toHaveLength(2);
  });

  test("reads the loaded part again at the size it had", async () => {
    const calls = serve(({ path, continuation }) =>
      path.includes("limit=")
        ? batch([4, 5, 6], "c")
        : twoBatches({ path, continuation }),
    );
    const list = new PagedList<Item>();
    await list.start("/api/items");
    await list.loadMore();

    await list.reload();

    expect(calls.at(-1)).toEqual({
      path: "/api/items?limit=3",
      continuation: null,
    });
    expect(ids(list)).toEqual([4, 5, 6]);
    expect(list.next).toBe("c");
  });

  test("goes on from a batch that arrived inside another answer", async () => {
    const calls = serve(() => batch([2], null));
    const list = new PagedList<Item>();

    list.seed("/api/items", { items: [{ id: 1 }], next: "b" });
    await list.loadMore();

    expect(ids(list)).toEqual([1, 2]);
    expect(calls).toEqual([{ path: "/api/items", continuation: "b" }]);
  });
});
