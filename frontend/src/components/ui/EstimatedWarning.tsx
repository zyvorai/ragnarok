// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { AlertTriangle } from "lucide-react";

export default function EstimatedWarning() {
  return (
    <div className="glass-alert-warn mb-4 flex items-center gap-2 text-sm text-warning">
      <AlertTriangle className="h-4 w-4 flex-shrink-0" />
      Prometheus is unreachable. Showing estimated values.
    </div>
  );
}
