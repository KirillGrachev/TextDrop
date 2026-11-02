import { describe, expect, it } from "vitest";

import { cn } from "@/lib/utils";

describe("cn", () => {
  it("разрешает конфликты Tailwind в пользу последнего класса", () => {
    expect(cn("p-2", "p-4")).toBe("p-4");
  });

  it("отбрасывает ложные условия", () => {
    const active = false;
    const missing = undefined;
    expect(cn("bg-card", active && "bg-primary", missing, "rounded-lg")).toBe("bg-card rounded-lg");
  });
});
