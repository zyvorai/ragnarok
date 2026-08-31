// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, beforeEach } from "vitest";
import {
  migrateTheme,
  applyThemeToDocument,
  THEME_CYCLE,
  type ThemeId,
} from "@/stores/theme";

describe("migrateTheme", () => {
  it("maps dark legacy themes to dark", () => {
    expect(migrateTheme("dark")).toBe("dark");
    expect(migrateTheme("steel")).toBe("dark");
    expect(migrateTheme("aurora")).toBe("dark");
    expect(migrateTheme("classic")).toBe("dark");
    expect(migrateTheme("midnight")).toBe("dark");
    expect(migrateTheme("obsidian")).toBe("dark");
  });

  it("maps light and tahoe to light", () => {
    expect(migrateTheme("light")).toBe("light");
    expect(migrateTheme("tahoe")).toBe("light");
  });

  it("defaults unknown values to light", () => {
    expect(migrateTheme("not-a-theme")).toBe("light");
    expect(migrateTheme(null)).toBe("light");
  });
});

describe("applyThemeToDocument", () => {
  beforeEach(() => {
    document.documentElement.className = "";
    document.documentElement.removeAttribute("data-theme");
  });

  it("applies editorial-light class", () => {
    applyThemeToDocument("light");
    expect(document.documentElement.classList.contains("editorial-light")).toBe(true);
    expect(document.documentElement.classList.contains("editorial-dark")).toBe(false);
    expect(document.documentElement.getAttribute("data-theme")).toBe("light");
  });

  it("applies editorial-dark and dark classes", () => {
    applyThemeToDocument("dark");
    expect(document.documentElement.classList.contains("editorial-dark")).toBe(true);
    expect(document.documentElement.classList.contains("dark")).toBe(true);
    expect(document.documentElement.getAttribute("data-theme")).toBe("dark");
  });

  it("clears opposite theme when switching", () => {
    applyThemeToDocument("dark");
    applyThemeToDocument("light");
    expect(document.documentElement.classList.contains("editorial-dark")).toBe(false);
    expect(document.documentElement.classList.contains("editorial-light")).toBe(true);
  });
});

describe("THEME_CYCLE", () => {
  it("has light → dark order", () => {
    expect(THEME_CYCLE).toEqual(["light", "dark"] satisfies ThemeId[]);
  });
});
