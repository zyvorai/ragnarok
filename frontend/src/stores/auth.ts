// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { create } from "zustand";
import { persist, createJSONStorage } from "zustand/middleware";

export const AUTH_STORAGE_KEY = "ragnarok-auth";

interface User {
  id: string;
  username: string;
  email: string;
  role: string;
}

interface AuthState {
  token: string | null;
  refreshToken: string | null;
  user: User | null;
  permissions: string[];
  allowedNamespaces: string[];
  isAuthenticated: boolean;
  login: (token: string, refreshToken: string, user: User) => void;
  logout: () => void;
  setToken: (token: string) => void;
  setPermissions: (permissions: string[]) => void;
  setAllowedNamespaces: (namespaces: string[]) => void;
}

export const useAuthStore = create<AuthState>()(
  persist(
    (set) => ({
      token: null,
      refreshToken: null,
      user: null,
      permissions: [],
      allowedNamespaces: [],
      isAuthenticated: false,
      login: (token, refreshToken, user) =>
        set({ token, refreshToken, user, isAuthenticated: true }),
      logout: () =>
        set({
          token: null,
          refreshToken: null,
          user: null,
          permissions: [],
          allowedNamespaces: [],
          isAuthenticated: false,
        }),
      setToken: (token) => set({ token }),
      setPermissions: (permissions) => set({ permissions }),
      setAllowedNamespaces: (allowedNamespaces) => set({ allowedNamespaces }),
    }),
    {
      name: AUTH_STORAGE_KEY,
      storage: createJSONStorage(() => sessionStorage),
      partialize: (state) => ({
        token: state.token,
        refreshToken: state.refreshToken,
        user: state.user,
        permissions: state.permissions,
        allowedNamespaces: state.allowedNamespaces,
        isAuthenticated: state.isAuthenticated,
      }),
    },
  ),
);
