// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import {
  LineChart,
  Line,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  Legend,
  ResponsiveContainer,
} from "recharts";
import { CARD_SURFACE_CLASS } from "@/utils/formClasses";

interface MetricsChartProps {
  data: Array<{
    timestamp: string;
    cpu: number;
    memory: number;
  }>;
  title: string;
}

export default function MetricsChart({ data, title }: MetricsChartProps) {
  return (
    <div className={CARD_SURFACE_CLASS}>
      <div className="overview-section-header mb-4">
        <p className="section-label">Metrics</p>
        <h3 className="section-title !mt-0 !text-sm">{title}</h3>
      </div>
      <ResponsiveContainer width="100%" height={280}>
        <LineChart data={data}>
          <CartesianGrid strokeDasharray="3 3" stroke="#1a1f2e" />
          <XAxis
            dataKey="timestamp"
            stroke="#808080"
            style={{ fontSize: "10px", fontFamily: "monospace" }}
            tickLine={false}
          />
          <YAxis
            stroke="#808080"
            style={{ fontSize: "10px", fontFamily: "monospace" }}
            tickLine={false}
          />
          <Tooltip
            contentStyle={{
              backgroundColor: "#161b27",
              border: "1px solid rgba(180, 85, 60, 0.2)",
              borderRadius: "6px",
              fontSize: "12px",
              fontFamily: "monospace",
            }}
            labelStyle={{ color: "#dcdcdc" }}
          />
          <Legend
            wrapperStyle={{ fontSize: "11px" }}
          />
          <Line
            type="monotone"
            dataKey="cpu"
            stroke="#32cd32"
            strokeWidth={2}
            name="CPU %"
            dot={false}
            activeDot={{ r: 3, fill: "#32cd32" }}
          />
          <Line
            type="monotone"
            dataKey="memory"
            stroke="#6496ff"
            strokeWidth={2}
            name="Memory %"
            dot={false}
            activeDot={{ r: 3, fill: "#6496ff" }}
          />
        </LineChart>
      </ResponsiveContainer>
    </div>
  );
}
