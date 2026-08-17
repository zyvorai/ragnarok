// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

interface SkeletonProps {
  variant?: "text" | "block" | "circle";
  width?: string | number;
  height?: string | number;
  className?: string;
}

/** Shimmering placeholder — reuses the `.skeleton` class already defined
 * (and theme-aware) in src/styles/machina-themes.css. */
export default function Skeleton({ variant = "block", width, height, className = "" }: SkeletonProps) {
  const shape =
    variant === "text" ? "h-4 rounded" : variant === "circle" ? "rounded-full" : "rounded-lg";
  return (
    <div
      className={`skeleton ${shape} ${className}`}
      style={{ width, height: height ?? (variant === "text" ? undefined : "1rem") }}
      aria-hidden="true"
    />
  );
}

/** A full-page loading placeholder shaped like a typical dash-card page:
 * header row + a grid of stat tiles + a table-ish block. Drop-in
 * replacement for `<LoadingSpinner />` on pages that fully replace their
 * content while loading. */
export function SkeletonPage() {
  return (
    <div className="space-y-4" aria-busy="true" aria-live="polite">
      <Skeleton height={88} className="w-full" />
      <div className="grid grid-cols-2 lg:grid-cols-4 gap-4">
        {Array.from({ length: 4 }).map((_, i) => (
          <Skeleton key={i} height={92} />
        ))}
      </div>
      <Skeleton height={280} className="w-full" />
    </div>
  );
}
