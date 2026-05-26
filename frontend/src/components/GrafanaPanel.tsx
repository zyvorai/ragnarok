// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

type GrafanaPanelProps = {
  url: string;
  title?: string;
  height?: number;
};

/** Sandboxed Grafana embed for in-app monitoring (Track 3). */
export default function GrafanaPanel({ url, title = "Grafana", height = 480 }: GrafanaPanelProps) {
  return (
    <div className="bg-surface-100 border border-primary-700/20 rounded-lg overflow-hidden">
      <div className="px-4 py-2 border-b border-primary-700/20 flex items-center justify-between gap-2">
        <span className="text-sm font-medium text-white">{title}</span>
        <a
          href={url}
          target="_blank"
          rel="noopener noreferrer"
          className="text-xs text-primary-400 hover:text-primary-300"
        >
          Open in new tab
        </a>
      </div>
      <iframe
        title={title}
        src={url}
        className="w-full bg-surface-200"
        style={{ height, border: 0 }}
        sandbox="allow-scripts allow-same-origin allow-forms allow-popups"
        referrerPolicy="no-referrer"
      />
    </div>
  );
}
