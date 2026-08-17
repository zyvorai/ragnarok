// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useTranslation } from "react-i18next";
import { APP_VERSION } from "@/utils/appInfo";

export function LoginBuildInfo() {
  const { t } = useTranslation();
  return (
    <p className="text-[10px] text-slate-600 text-center mt-2">
      {t("login.buildInfo", { version: APP_VERSION })}
    </p>
  );
}
