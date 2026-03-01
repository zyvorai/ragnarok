import type { VmStatus } from "@/types";

/** Map VM status to a Tailwind background color class for the status dot. */
export function getStatusDotColor(status: VmStatus | string): string {
  switch (status.toLowerCase()) {
    case "running":
      return "bg-green-500";
    case "stopped":
      return "bg-slate-500";
    case "starting":
      return "bg-blue-500";
    case "paused":
      return "bg-yellow-500";
    case "failed":
      return "bg-red-500";
    default:
      return "bg-slate-500";
  }
}
