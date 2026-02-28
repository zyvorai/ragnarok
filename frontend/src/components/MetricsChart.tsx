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
    <div className="bg-slate-800 rounded-lg p-6 border border-slate-700">
      <h3 className="text-lg font-semibold text-white mb-4">{title}</h3>
      <ResponsiveContainer width="100%" height={300}>
        <LineChart data={data}>
          <CartesianGrid strokeDasharray="3 3" stroke="#374151" />
          <XAxis
            dataKey="timestamp"
            stroke="#9ca3af"
            style={{ fontSize: "12px" }}
          />
          <YAxis stroke="#9ca3af" style={{ fontSize: "12px" }} />
          <Tooltip
            contentStyle={{
              backgroundColor: "#1e293b",
              border: "1px solid #475569",
              borderRadius: "0.5rem",
            }}
            labelStyle={{ color: "#e2e8f0" }}
          />
          <Legend />
          <Line
            type="monotone"
            dataKey="cpu"
            stroke="#60a5fa"
            strokeWidth={2}
            name="CPU %"
            dot={false}
          />
          <Line
            type="monotone"
            dataKey="memory"
            stroke="#34d399"
            strokeWidth={2}
            name="Memory %"
            dot={false}
          />
        </LineChart>
      </ResponsiveContainer>
    </div>
  );
}
