// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import GuestRoute from "./GuestRoute";

const mockUseAuthStore = vi.fn();
const mockAddToast = vi.fn();

vi.mock("@/stores/auth", () => ({
  useAuthStore: (selector: (s: { isAuthenticated: boolean }) => unknown) =>
    mockUseAuthStore(selector),
}));

vi.mock("@/stores/toast", () => ({
  useToastStore: (selector: (s: { addToast: typeof mockAddToast }) => unknown) =>
    selector({ addToast: mockAddToast }),
}));

const mockUseAuthHydrated = vi.fn(() => true);

vi.mock("@/hooks/useAuthHydrated", () => ({
  useAuthHydrated: () => mockUseAuthHydrated(),
}));

vi.mock("@/components/auth/AuthRouteFallback", () => ({
  default: () => <div>Loading auth…</div>,
}));

describe("GuestRoute", () => {
  beforeEach(() => {
    mockUseAuthStore.mockReset();
    mockAddToast.mockReset();
    mockUseAuthHydrated.mockReturnValue(true);
  });

  it("shows loading fallback while auth is hydrating", () => {
    mockUseAuthHydrated.mockReturnValue(false);
    mockUseAuthStore.mockImplementation((selector) =>
      selector({ isAuthenticated: false }),
    );

    render(
      <MemoryRouter initialEntries={["/login"]}>
        <Routes>
          <Route
            path="/login"
            element={
              <GuestRoute>
                <div>Sign-in form</div>
              </GuestRoute>
            }
          />
        </Routes>
      </MemoryRouter>,
    );

    expect(screen.getByText(/loading auth/i)).toBeInTheDocument();
  });

  it("renders children when not authenticated", () => {
    mockUseAuthStore.mockImplementation((selector) =>
      selector({ isAuthenticated: false }),
    );

    render(
      <MemoryRouter initialEntries={["/login"]}>
        <Routes>
          <Route
            path="/login"
            element={
              <GuestRoute>
                <div>Sign-in form</div>
              </GuestRoute>
            }
          />
        </Routes>
      </MemoryRouter>,
    );

    expect(screen.getByText("Sign-in form")).toBeInTheDocument();
  });

  it("redirects to home when already authenticated", () => {
    mockUseAuthStore.mockImplementation((selector) =>
      selector({ isAuthenticated: true }),
    );

    render(
      <MemoryRouter initialEntries={["/login"]}>
        <Routes>
          <Route
            path="/login"
            element={
              <GuestRoute>
                <div>Sign-in form</div>
              </GuestRoute>
            }
          />
          <Route path="/" element={<div>Dashboard home</div>} />
        </Routes>
      </MemoryRouter>,
    );

    expect(screen.getByText("Dashboard home")).toBeInTheDocument();
    expect(mockAddToast).toHaveBeenCalled();
  });

  it("redirects to a preserved destination when from state is set", () => {
    mockUseAuthStore.mockImplementation((selector) =>
      selector({ isAuthenticated: true }),
    );

    render(
      <MemoryRouter
        initialEntries={[{ pathname: "/login", state: { from: "/vms" } }]}
      >
        <Routes>
          <Route
            path="/login"
            element={
              <GuestRoute>
                <div>Sign-in form</div>
              </GuestRoute>
            }
          />
          <Route path="/vms" element={<div>VM list</div>} />
        </Routes>
      </MemoryRouter>,
    );

    expect(screen.getByText("VM list")).toBeInTheDocument();
    expect(screen.queryByText("Sign-in form")).not.toBeInTheDocument();
  });
});
