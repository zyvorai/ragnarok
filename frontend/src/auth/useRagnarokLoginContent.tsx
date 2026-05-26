// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import {
  Server,
  HardDrive,
  LayoutDashboard,
  Cloud,
  Boxes,
  Shield,
  Radar,
  Lock,
  Fingerprint,
} from "lucide-react";
import type { PremiumLoginFeature, PremiumLoginPill } from "@/components/PremiumLoginShell";

export function useRagnarokLoginContent() {
  const { t } = useTranslation();

  const taglineOverride = import.meta.env.VITE_PRODUCT_TAGLINE?.trim();

  const heroHeadline = useMemo(
    () => (
      <>
        {t("login.heroTitleLine1")}
        <br />
        <span className="login-text-gradient">{t("login.heroTitleLine2")}</span>
      </>
    ),
    [t],
  );

  const features: PremiumLoginFeature[] = useMemo(
    () => [
      {
        icon: <Lock className="w-5 h-5 text-amber-100" />,
        gradient: "from-amber-500/95 to-orange-800/95",
        glow: "shadow-amber-500/25",
        title: t("login.features.confidential.title"),
        tag: t("login.features.confidential.tag"),
        description: t("login.features.confidential.description"),
        highlight: true,
      },
      {
        icon: <Server className="w-5 h-5 text-violet-100" />,
        gradient: "from-violet-500/95 to-purple-800/95",
        glow: "shadow-violet-500/25",
        title: t("login.features.vm.title"),
        tag: t("login.features.vm.tag"),
        description: t("login.features.vm.description"),
      },
      {
        icon: <HardDrive className="w-5 h-5 text-blue-100" />,
        gradient: "from-blue-500/95 to-indigo-800/95",
        glow: "shadow-blue-500/25",
        title: t("login.features.storage.title"),
        tag: t("login.features.storage.tag"),
        description: t("login.features.storage.description"),
      },
      {
        icon: <LayoutDashboard className="w-5 h-5 text-fuchsia-100" />,
        gradient: "from-fuchsia-500/95 to-pink-800/95",
        glow: "shadow-fuchsia-500/25",
        title: t("login.features.ai.title"),
        tag: t("login.features.ai.tag"),
        description: t("login.features.ai.description"),
      },
      {
        icon: <Cloud className="w-5 h-5 text-cyan-100" />,
        gradient: "from-cyan-500/95 to-teal-800/95",
        glow: "shadow-cyan-500/25",
        title: t("login.features.cluster.title"),
        tag: t("login.features.cluster.tag"),
        description: t("login.features.cluster.description"),
      },
    ],
    [t],
  );

  const pills: PremiumLoginPill[] = useMemo(
    () => [
      { icon: <Boxes className="w-3 h-3" />, label: t("login.pills.kubevirt"), glow: true },
      { icon: <Shield className="w-3 h-3" />, label: t("login.pills.confidential") },
      { icon: <Fingerprint className="w-3 h-3" />, label: t("login.pills.aether") },
      { icon: <Lock className="w-3 h-3" />, label: t("login.pills.attestation") },
      { label: t("login.pills.multiCluster") },
      { icon: <Radar className="w-3 h-3" />, label: t("login.pills.observability") },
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
