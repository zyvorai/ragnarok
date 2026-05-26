// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import "@/i18n";
import SessionExpiryBanner from "./SessionExpiryBanner";

const mockDismiss = vi.fn();
const mockExtendSession = vi.fn();
const mockAddToast = vi.fn();

vi.mock("@/hooks/useSessionExpiryWarning", () => ({
  useSessionExpiryWarning: () => ({
    visible: true,
    secondsLeft: 90,
    minutesLeft: 2,
    extending: false,
    dismiss: mockDismiss,
    extendSession: mockExtendSession,
  }),
}));

vi.mock("@/stores/toast", () => ({
  useToastStore: (selector: (s: { addToast: typeof mockAddToast }) => unknown) =>
    selector({ addToast: mockAddToast }),
}));

describe("SessionExpiryBanner", () => {
  beforeEach(() => {
    mockDismiss.mockReset();
    mockExtendSession.mockReset();
    mockAddToast.mockReset();
    mockExtendSession.mockResolvedValue(false);
  });

  it("renders the expiry warning and actions", () => {
    render(<SessionExpiryBanner />);
    expect(screen.getByText(/session expires in/i)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /stay signed in/i })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /dismiss/i })).toBeInTheDocument();
  });

  it("calls dismiss when the dismiss control is clicked", () => {
    render(<SessionExpiryBanner />);
    fireEvent.click(screen.getByRole("button", { name: /dismiss/i }));
    expect(mockDismiss).toHaveBeenCalledTimes(1);
  });

  it("shows a success toast when extend succeeds", async () => {
    mockExtendSession.mockResolvedValue(true);
    render(<SessionExpiryBanner />);
    fireEvent.click(screen.getByRole("button", { name: /stay signed in/i }));
    await waitFor(() =>
      expect(mockAddToast).toHaveBeenCalledWith("Session extended.", "success"),
    );
    expect(mockDismiss).toHaveBeenCalled();
  });

  it("shows an error toast when extend fails", async () => {
    render(<SessionExpiryBanner />);
    fireEvent.click(screen.getByRole("button", { name: /stay signed in/i }));
    await waitFor(() =>
      expect(mockAddToast).toHaveBeenCalledWith(
        "Could not extend your session. Sign in again if you are signed out.",
        "error",
      ),
    );
  });
});
