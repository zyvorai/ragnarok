// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ReactNode } from "react";
import { PANEL_CARD_CLASS } from "@/utils/formClasses";

type Props = {
  children: ReactNode;
  className?: string;
};

/** Inline Aether glass panel for nested list items and sub-panels. */
export default function PanelCard({ children, className = "" }: Props) {
  return <div className={`${PANEL_CARD_CLASS} ${className}`}>{children}</div>;
}
