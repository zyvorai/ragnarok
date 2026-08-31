// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ReactNode } from "react";
import { Link } from "react-router-dom";

export type CompareColumn = {
  id: string;
  title: string;
  tagline?: string;
  learnMoreTo?: string;
  learnMoreLabel?: string;
};

export type CompareRow = {
  label: string;
  values: Record<string, ReactNode>;
};

type Props = {
  columns: CompareColumn[];
  rows: CompareRow[];
  className?: string;
};

/** AirPods-style compare models matrix. */
export default function CompareTable({ columns, rows, className = "" }: Props) {
  return (
    <div className={`ed-compare ${className}`}>
      <div
        className="ed-compare-head"
        style={{ gridTemplateColumns: `minmax(8rem,1.2fr) repeat(${columns.length}, minmax(0,1fr))` }}
      >
        <div className="ed-compare-corner" aria-hidden />
        {columns.map((col) => (
          <div key={col.id} className="ed-compare-col">
            <h3 className="ed-compare-title">{col.title}</h3>
            {col.tagline ? <p className="ed-compare-tagline">{col.tagline}</p> : null}
            {col.learnMoreTo ? (
              <Link to={col.learnMoreTo} className="ed-learn-more">
                {col.learnMoreLabel ?? "Learn more"}
              </Link>
            ) : null}
          </div>
        ))}
      </div>
      {rows.map((row) => (
        <div
          key={row.label}
          className="ed-compare-row"
          style={{ gridTemplateColumns: `minmax(8rem,1.2fr) repeat(${columns.length}, minmax(0,1fr))` }}
        >
          <div className="ed-compare-label">{row.label}</div>
          {columns.map((col) => (
            <div key={col.id} className="ed-compare-cell">
              {row.values[col.id] ?? "—"}
            </div>
          ))}
        </div>
      ))}
    </div>
  );
}
