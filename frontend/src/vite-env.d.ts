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
