// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

/// <reference types="vite/client" />

interface ImportMetaEnv {
  readonly VITE_API_URL?: string;
  readonly VITE_APP_VERSION?: string;
  readonly VITE_LOGIN_ACCENT?:
    | "blue"
    | "amber"
    | "orange"
    | "violet"
    | "rose"
    | "cyan"
    | "copper"
    | "steel";
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}
