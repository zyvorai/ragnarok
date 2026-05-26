// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Sun, Moon, Languages } from "lucide-react";
import { useTranslation } from "react-i18next";
import i18n from "@/i18n";
import { useThemeStore } from "@/stores/theme";

const LANG_KEY = "ragnarok-lang";

export function AuthPageControls() {
  const { t, i18n: i18nInstance } = useTranslation();
  const theme = useThemeStore((s) => s.theme);
  const cycleTheme = useThemeStore((s) => s.cycleTheme);

  const setLanguage = (lng: string) => {
    localStorage.setItem(LANG_KEY, lng);
    void i18n.changeLanguage(lng);
  };

  return (
    <div className="login-auth-controls">
      <label className="login-auth-control login-auth-control-select">
        <Languages className="h-3.5 w-3.5 shrink-0 opacity-70" aria-hidden />
        <span className="sr-only">{t("login.languageLabel")}</span>
        <select
          value={i18nInstance.language?.split("-")[0] ?? "en"}
          onChange={(e) => setLanguage(e.target.value)}
          aria-label={t("login.languageLabel")}
          className="login-auth-select"
        >
          <option value="en">EN</option>
          <option value="es">ES</option>
        </select>
      </label>
      <button
        type="button"
        onClick={cycleTheme}
        className="login-auth-control"
        aria-label={theme === "dark" ? t("login.themeLight") : t("login.themeDark")}
      >
        {theme === "dark" ? <Sun className="h-4 w-4" /> : <Moon className="h-4 w-4" />}
      </button>
    </div>
  );
}
