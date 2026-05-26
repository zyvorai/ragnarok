// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen, fireEvent } from "@testing-library/react";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import "@/i18n";
import { LoginSessionBanner } from "./LoginSessionBanner";

const mockNavigate = vi.fn();

vi.mock("react-router-dom", async (importOriginal) => {
  const mod = await importOriginal<typeof import("react-router-dom")>();
  return {
    ...mod,
    useNavigate: () => mockNavigate,
  };
});

function renderBanner(entry: string | { pathname: string; state?: object }) {
  const initialEntry = typeof entry === "string" ? entry : entry;
  return render(
    <MemoryRouter initialEntries={[initialEntry]}>
      <Routes>
        <Route path="/login" element={<LoginSessionBanner />} />
      </Routes>
    </MemoryRouter>,
  );
}

describe("LoginSessionBanner", () => {
  beforeEach(() => {
    mockNavigate.mockReset();
  });

  it("shows session expired banner from query", () => {
    renderBanner("/login?reason=session_expired");
    expect(screen.getByText(/session expired/i)).toBeInTheDocument();
  });

  it("keeps session expired banner after query is stripped", async () => {
    renderBanner("/login?reason=session_expired");
    expect(mockNavigate).toHaveBeenCalled();
    expect(screen.getByText(/session expired/i)).toBeInTheDocument();
  });

  it("shows signed out banner from location state", () => {
    renderBanner({ pathname: "/login", state: { reason: "signed_out" } });
    expect(screen.getByText(/signed out/i)).toBeInTheDocument();
  });

  it("shows auth required with destination path", () => {
    renderBanner({
      pathname: "/login",
      state: { reason: "auth_required", from: "/vms" },
    });
    expect(screen.getByText(/sign in to access/i)).toBeInTheDocument();
  });

  it("shows generic auth required when from is an unsafe redirect", () => {
    renderBanner({
      pathname: "/login",
      state: { reason: "auth_required", from: "//evil.com" },
    });
    expect(screen.getByText(/sign in to access/i)).toBeInTheDocument();
    expect(screen.queryByText(/evil/i)).not.toBeInTheDocument();
  });

  it("dismisses the banner", () => {
    renderBanner({ pathname: "/login", state: { reason: "signed_out" } });
    fireEvent.click(screen.getByRole("button", { name: /dismiss/i }));
    expect(screen.queryByText(/signed out/i)).not.toBeInTheDocument();
  });
});
