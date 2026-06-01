// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Link } from "react-router-dom";
import { AlertTriangle, Cpu, Server, Shield } from "lucide-react";

export type PriorityItem = {
  id: string;
  title: string;
  detail: string;
  state: "hot" | "warn" | "good";
  href: string;
  icon?: "vm" | "incident" | "capacity" | "security";
};

const ICONS = {
  vm: Server,
  incident: AlertTriangle,
  capacity: Cpu,
  security: Shield,
};

type Props = {
  items: PriorityItem[];
};

export default function PriorityPanel({ items }: Props) {
  return (
    <section className="priority-panel" data-testid="priority-panel">
      <div className="priority-header">Priority queue</div>
      {items.length === 0 ? (
        <div className="px-4 py-8 text-sm text-slate-500 text-center">
          No urgent items — fleet looks healthy.
        </div>
      ) : (
        items.slice(0, 5).map((item) => {
          const Icon = ICONS[item.icon ?? "vm"];
          return (
            <Link
              key={item.id}
              to={item.href}
              className={`priority-item state-${item.state} no-underline hover:bg-[#161B24] transition-colors`}
            >
              <div className="flex h-9 w-9 items-center justify-center rounded-lg border border-[#1F2937] bg-[#161B24]">
                <Icon className="h-4 w-4 text-slate-300" />
              </div>
              <div className="min-w-0">
                <strong className="block text-sm text-white">{item.title}</strong>
                <span className="block text-xs text-slate-400 mt-0.5 line-clamp-2">{item.detail}</span>
              </div>
              <span className={`text-[10px] font-bold uppercase tracking-wide priority-state ${item.state}`}>
                {item.state}
              </span>
            </Link>
          );
        })
      )}
    </section>
  );
}
