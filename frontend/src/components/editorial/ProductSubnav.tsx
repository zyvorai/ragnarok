// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ReactNode } from "react";
import { Link } from "react-router-dom";

export type ProductSubnavLink = {
  label: string;
  href: string;
  external?: boolean;
};

type Props = {
  brand?: string;
  brandTo?: string;
  links: ProductSubnavLink[];
  cta?: { label: string; to?: string; onClick?: () => void };
  trailing?: ReactNode;
};

/**
 * AirPods-style sticky product localnav — brand, section links, blue CTA.
 * Sits under the global `.ed-nav` when a page needs in-product chapters.
 */
export default function ProductSubnav({
  brand = "Ragnarok",
  brandTo = "/",
  links,
  cta,
  trailing,
}: Props) {
  return (
    <nav className="ed-product-subnav" aria-label={brand}>
      <div className="ed-product-subnav-inner">
        <Link to={brandTo} className="ed-product-subnav-brand">
          {brand}
        </Link>
        <div className="ed-product-subnav-links">
          {links.map((link) =>
            link.external || link.href.startsWith("http") ? (
              <a
                key={link.href}
                className="ed-product-subnav-link"
                href={link.href}
                target="_blank"
                rel="noopener noreferrer"
              >
                {link.label}
              </a>
            ) : link.href.startsWith("#") ? (
              <a key={link.href} className="ed-product-subnav-link" href={link.href}>
                {link.label}
              </a>
            ) : (
              <Link key={link.href} className="ed-product-subnav-link" to={link.href}>
                {link.label}
              </Link>
            ),
          )}
        </div>
        <div className="ed-product-subnav-utils">
          {trailing}
          {cta ? (
            cta.onClick ? (
              <button type="button" className="ed-product-subnav-cta" onClick={cta.onClick}>
                {cta.label}
              </button>
            ) : cta.to ? (
              <Link to={cta.to} className="ed-product-subnav-cta">
                {cta.label}
              </Link>
            ) : null
          ) : null}
        </div>
      </div>
    </nav>
  );
}
