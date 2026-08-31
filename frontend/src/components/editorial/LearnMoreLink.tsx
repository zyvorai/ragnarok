// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Link } from "react-router-dom";

type Props = {
  to?: string;
  href?: string;
  onClick?: () => void;
  children: string;
  className?: string;
};

/** Apple-style “Learn more ›” link. */
export default function LearnMoreLink({ to, href, onClick, children, className = "" }: Props) {
  const cls = `ed-learn-more ${className}`;
  if (to) {
    return (
      <Link to={to} className={cls}>
        {children}
      </Link>
    );
  }
  if (href) {
    return (
      <a href={href} className={cls}>
        {children}
      </a>
    );
  }
  return (
    <button type="button" onClick={onClick} className={cls}>
      {children}
    </button>
  );
}
