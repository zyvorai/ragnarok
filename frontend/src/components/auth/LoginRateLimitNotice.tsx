// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useTranslation } from "react-i18next";
import { useRateLimitCountdown } from "@/hooks/useRateLimitCountdown";

export function LoginRateLimitNotice({
  message,
  retryAfterSeconds,
}: {
  message: string;
  retryAfterSeconds?: number;
}) {
  const { t } = useTranslation();
  const remaining = useRateLimitCountdown(retryAfterSeconds);

  return (
    <div className="login-banner login-banner-warning mb-6" role="alert">
      <p className="text-sm text-amber-200">{message}</p>
      {remaining > 0 ? (
        <p className="text-xs text-amber-200/80 mt-1.5">
          {t("login.rateLimitCountdown", { seconds: remaining })}
        </p>
      ) : null}
    </div>
  );
}
