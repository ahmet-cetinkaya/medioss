import { describe, expect, test } from "bun:test";
import { cardCoverUrl } from "./card-cover";

describe("cardCoverUrl", () => {
  test("asks for the card size", () => {
    expect(cardCoverUrl("/api/articles/media/4")).toBe(
      "/api/articles/media/4?size=card",
    );
  });

  test("keeps an existing parameter", () => {
    expect(cardCoverUrl("/api/meditation/programs/2/cover?v=3")).toBe(
      "/api/meditation/programs/2/cover?v=3&size=card",
    );
  });

  test("leaves a missing cover missing", () => {
    expect(cardCoverUrl(null)).toBeNull();
  });
});
