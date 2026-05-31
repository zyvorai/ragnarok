// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ReactNode } from "react";
import { TABLE_CONTAINER_CLASS } from "@/utils/formClasses";

type Props = {
  children: ReactNode;
  className?: string;
};

/** Aether dash-card-flush wrapper for data tables. */
export default function DataTableShell({ children, className = "" }: Props) {
  return <div className={`${TABLE_CONTAINER_CLASS} ${className}`}>{children}</div>;
}
