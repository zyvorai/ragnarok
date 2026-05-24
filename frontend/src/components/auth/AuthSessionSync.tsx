import { useAuthSessionSync } from "@/hooks/useAuthSessionSync";

/** Mount once at app root — keeps auth state aligned across tabs. */
export default function AuthSessionSync() {
  useAuthSessionSync();
  return null;
}
