// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { AlertTriangle } from "lucide-react";

export default function EstimatedWarning() {
  return (
    <div className="flex items-center gap-2 mb-4 px-4 py-2 bg-warning/10 border border-warning/30 rounded-lg text-warning text-sm">
      <AlertTriangle className="h-4 w-4 flex-shrink-0" />
      Prometheus is unreachable. Showing estimated values.
    </div>
  );
}
