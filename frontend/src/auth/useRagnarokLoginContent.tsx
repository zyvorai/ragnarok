// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { Server, Boxes, Shield } from "lucide-react";
import type { PremiumLoginFeature, PremiumLoginPill } from "@/components/PremiumLoginShell";

export function useRagnarokLoginContent() {
  const { t } = useTranslation();

  const taglineOverride = import.meta.env.VITE_PRODUCT_TAGLINE?.trim();

  const heroHeadline = useMemo(
    () => (
      <>
        {t("login.heroTitleLine1")}
        <br />
        {t("login.heroTitleLine2")}
      </>
    ),
    [t],
  );

  const features: PremiumLoginFeature[] = useMemo(
    () => [
      {
        icon: <Server className="w-5 h-5 text-white" />,
        gradient: "from-blue-500/95 to-indigo-800/95",
        glow: "shadow-blue-500/25",
        title: t("login.features.inventory.title"),
        tag: t("login.features.inventory.tag"),
        description: t("login.features.inventory.description"),
      },
      {
        icon: <Boxes className="w-5 h-5 text-white" />,
        gradient: "from-cyan-500/95 to-teal-800/95",
        glow: "shadow-blue-500/25",
        title: t("login.features.workloads.title"),
        tag: t("login.features.workloads.tag"),
        description: t("login.features.workloads.description"),
      },
      {
        icon: <Shield className="w-5 h-5 text-white" />,
        gradient: "from-violet-500/95 to-purple-800/95",
        glow: "shadow-blue-500/25",
        title: t("login.features.pools.title"),
        tag: t("login.features.pools.tag"),
        description: t("login.features.pools.description"),
      },
    ],
    [t],
  );

  const pills: PremiumLoginPill[] = useMemo(
    () => [
      { icon: <Boxes className="w-3 h-3" />, label: t("login.pills.pods"), glow: true },
      { icon: <Server className="w-3 h-3" />, label: t("login.pills.runtimeClass") },
      { icon: <Shield className="w-3 h-3" />, label: t("login.pills.rbac") },
    ],
    [t],
  );

  return {
    heroHeadline,
    heroSubheadline: t("login.heroSubheadline"),
    productSubtitle: taglineOverride || t("login.productSubtitle"),
    mobileSubtitle: taglineOverride || t("login.productSubtitle"),
    panelTitle: t("login.welcomeBack"),
    panelSubtitle: t("login.panelSubtitle"),
    panelHintOidc: t("login.panelHintOidc"),
    features,
    pills,
  };
}
