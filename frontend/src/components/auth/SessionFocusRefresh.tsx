// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useTokenRefreshOnFocus } from "@/hooks/useTokenRefreshOnFocus";

/** Refreshes an expiring JWT when the user refocuses the app tab. */
export default function SessionFocusRefresh() {
  useTokenRefreshOnFocus();
  return null;
}
