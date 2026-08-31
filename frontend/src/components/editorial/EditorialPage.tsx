// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ReactNode } from "react";

type Props = {
  children: ReactNode;
  className?: string;
};

/** Page root for AirPods-style section stacking. */
export default function EditorialPage({ children, className = "" }: Props) {
  return <div className={`ed-page ${className}`}>{children}</div>;
}
