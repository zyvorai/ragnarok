// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import ProtectedRoute from "@/components/ProtectedRoute";

const mockUseAuthStore = vi.fn();

vi.mock("@/stores/auth", () => ({
  useAuthStore: (selector: (s: { isAuthenticated: boolean }) => unknown) =>
    mockUseAuthStore(selector),
}));

const mockUseAuthHydrated = vi.fn(() => true);

vi.mock("@/hooks/useAuthHydrated", () => ({
  useAuthHydrated: () => mockUseAuthHydrated(),
}));

vi.mock("@/components/auth/AuthRouteFallback", () => ({
  default: () => <div>Loading auth…</div>,
}));

describe("ProtectedRoute", () => {
  beforeEach(() => {
    mockUseAuthStore.mockReset();
    mockUseAuthHydrated.mockReturnValue(true);
  });

  it("shows loading fallback while auth is hydrating", () => {
    mockUseAuthHydrated.mockReturnValue(false);
    mockUseAuthStore.mockImplementation((selector) =>
      selector({ isAuthenticated: false }),
    );

    render(
      <MemoryRouter initialEntries={["/vms"]}>
        <Routes>
          <Route
            path="/vms"
            element={
              <ProtectedRoute>
                <div>VM list</div>
              </ProtectedRoute>
            }
          />
        </Routes>
      </MemoryRouter>,
    );

    expect(screen.getByText(/loading auth/i)).toBeInTheDocument();
  });

  it("renders children when authenticated", () => {
    mockUseAuthStore.mockImplementation((selector) =>
      selector({ isAuthenticated: true }),
    );

    render(
      <MemoryRouter initialEntries={["/vms"]}>
        <Routes>
          <Route
            path="/vms"
            element={
              <ProtectedRoute>
                <div>VM list</div>
              </ProtectedRoute>
            }
          />
        </Routes>
      </MemoryRouter>,
    );

    expect(screen.getByText("VM list")).toBeInTheDocument();
  });

  it("redirects to login when not authenticated", () => {
    mockUseAuthStore.mockImplementation((selector) =>
      selector({ isAuthenticated: false }),
    );

    render(
      <MemoryRouter initialEntries={["/vms"]}>
        <Routes>
          <Route
            path="/vms"
            element={
              <ProtectedRoute>
                <div>VM list</div>
              </ProtectedRoute>
            }
          />
          <Route path="/login" element={<div>Sign in</div>} />
        </Routes>
      </MemoryRouter>,
    );

    expect(screen.getByText("Sign in")).toBeInTheDocument();
  });
});
