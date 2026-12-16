import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { coreVersion, greet, maskPhone } from "../src/index.js";

const cases: { input: string | null; expected: string }[] = JSON.parse(
  readFileSync(new URL("../../core/tests/fixtures/mask_phone.json", import.meta.url), "utf8"),
);

describe("polycore", () => {
  it.each(cases)("maskPhone(%j)", ({ input, expected }) => {
    expect(maskPhone(input)).toBe(expected);
  });

  it("greets", () => {
    expect(greet("Ada")).toMatch(/^Hello, Ada!/);
  });

  it("turns a core error into a thrown Error", () => {
    expect(() => greet("   ")).toThrow("name must not be empty");
  });

  it("reports the core version", () => {
    expect(coreVersion()).toBe("0.1.0");
  });
});
