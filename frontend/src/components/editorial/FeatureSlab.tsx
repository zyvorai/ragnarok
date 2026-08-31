// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ReactNode } from "react";
import { Link } from "react-router-dom";

type Props = {
  title: string;
  description: string;
  to?: string;
  onClick?: () => void;
  children?: ReactNode;
};

/** Large feature tile (AirPods Heart Rate / ANC style). */
export default function FeatureSlab({ title, description, to, onClick, children }: Props) {
  const body = (
    <>
      <h3>{title}</h3>
      <p>{description}</p>
      {children}
    </>
  );

  if (to) {
    return (
      <Link to={to} className="ed-feature-slab">
        {body}
      </Link>
    );
  }

  if (onClick) {
    return (
      <button type="button" onClick={onClick} className="ed-feature-slab text-left w-full">
        {body}
      </button>
    );
  }

  return <div className="ed-feature-slab">{body}</div>;
}
