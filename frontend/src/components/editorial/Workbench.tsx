// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ReactNode } from "react";

type Props = {
  children: ReactNode;
  className?: string;
  flush?: boolean;
};

/** Interactive region for tables/forms — hairline workbench, not glass cards. */
export default function Workbench({ children, className = "", flush }: Props) {
  return (
    <div className={`ed-workbench ${flush ? "ed-workbench--flush" : ""} ${className}`}>
      {children}
    </div>
  );
}
