import { useTokenRefreshOnFocus } from "@/hooks/useTokenRefreshOnFocus";

/** Refreshes an expiring JWT when the user refocuses the app tab. */
export default function SessionFocusRefresh() {
  useTokenRefreshOnFocus();
  return null;
}
