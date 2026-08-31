// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import EditorialHero from "@/components/editorial/EditorialHero";
import LastUpdated from "@/components/ui/LastUpdated";

type Props = {
  username?: string;
  healthSummary: string;
  healthScore: number;
  onRefresh?: () => void;
  refreshing?: boolean;
  canWriteVm?: boolean;
  lastUpdatedAt?: number | null;
  pollError?: unknown;
};

/** Dashboard hero — delegates to EditorialHero. */
export default function DashboardHero({
  username,
  healthSummary,
  canWriteVm,
  lastUpdatedAt,
  pollError,
  onRefresh,
}: Props) {
  const title = username ? `Welcome back, ${username}.` : "Your fleet, at a glance.";

  return (
    <div data-testid="command-hero">
      <EditorialHero
        brand="Ragnarok"
        title={title}
        lede={healthSummary}
        actions={[
          ...(canWriteVm
            ? [{ label: "Create VM", to: "/vms/create", variant: "primary" as const }]
            : []),
          { label: "Browse VMs", to: "/vms", variant: "learn" as const },
        ]}
      />
      {(lastUpdatedAt !== undefined || onRefresh) && (
        <div className="ed-wrap flex justify-center gap-4 pb-2 text-sm text-[var(--ed-ink-tertiary)]">
          {lastUpdatedAt !== undefined && (
            <LastUpdated lastUpdatedAt={lastUpdatedAt} error={pollError} />
          )}
        </div>
      )}
    </div>
  );
}
