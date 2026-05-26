// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useAuthSessionSync } from "@/hooks/useAuthSessionSync";

/** Mount once at app root — keeps auth state aligned across tabs. */
export default function AuthSessionSync() {
  useAuthSessionSync();
  return null;
}
