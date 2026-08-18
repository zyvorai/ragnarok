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
  it("maps light to dark", () => {
    expect(migrateTheme("light")).toBe("dark");
  });

  it("maps midnight and obsidian to steel", () => {
    expect(migrateTheme("midnight")).toBe("steel");
    expect(migrateTheme("obsidian")).toBe("steel");
  });

  it("preserves valid themes", () => {
    expect(migrateTheme("dark")).toBe("dark");
    expect(migrateTheme("steel")).toBe("steel");
    expect(migrateTheme("aurora")).toBe("aurora");
  });

  it("defaults unknown values to tahoe", () => {
    expect(migrateTheme("not-a-theme")).toBe("tahoe");
    expect(migrateTheme(null)).toBe("tahoe");
  });
});

describe("applyThemeToDocument", () => {
  beforeEach(() => {
    document.documentElement.className = "";
    document.documentElement.removeAttribute("data-theme");
  });

  it("applies steel-theme class", () => {
    applyThemeToDocument("steel");
    expect(document.documentElement.classList.contains("steel-theme")).toBe(true);
    expect(document.documentElement.classList.contains("aurora-theme")).toBe(false);
    expect(document.documentElement.getAttribute("data-theme")).toBe("steel");
  });

  it("applies aurora-theme class", () => {
    applyThemeToDocument("aurora");
    expect(document.documentElement.classList.contains("aurora-theme")).toBe(true);
    expect(document.documentElement.classList.contains("steel-theme")).toBe(false);
  });

  it("clears theme classes for dark", () => {
    applyThemeToDocument("steel");
    applyThemeToDocument("dark");
    expect(document.documentElement.classList.contains("steel-theme")).toBe(false);
    expect(document.documentElement.classList.contains("aurora-theme")).toBe(false);
    expect(document.documentElement.classList.contains("dark")).toBe(true);
  });

  it("applies tahoe-theme class without dark", () => {
    applyThemeToDocument("tahoe");
    expect(document.documentElement.classList.contains("tahoe-theme")).toBe(true);
    expect(document.documentElement.classList.contains("dark")).toBe(false);
    expect(document.documentElement.getAttribute("data-theme")).toBe("tahoe");
  });
});

describe("THEME_CYCLE", () => {
  it("has dark → steel → aurora → classic → tahoe order", () => {
    expect(THEME_CYCLE).toEqual(["dark", "steel", "aurora", "classic", "tahoe"] satisfies ThemeId[]);
  });
});
