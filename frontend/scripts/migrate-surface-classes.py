#!/usr/bin/env python3
"""One-off: migrate bg-surface-* panels to Machina card-surface / input-field / table-header."""
from __future__ import annotations

import re
from pathlib import Path

SRC = Path(__file__).resolve().parents[1] / "src"

# Longer patterns first
REPLACEMENTS: list[tuple[str, str]] = [
    ("bg-surface-100 rounded-lg border border-primary-700/20 p-6 text-slate-400 text-sm", "card-surface p-6 text-slate-400 text-sm"),
    ("bg-surface-100 rounded-lg border border-primary-700/20 p-4 space-y-4", "card-surface p-4 space-y-4"),
    ("bg-surface-100 rounded-lg border border-primary-700/20 p-4 space-y-3", "card-surface p-4 space-y-3"),
    ("bg-surface-100 rounded-lg border border-primary-700/20 p-4", "card-surface p-4"),
    ("bg-surface-100 rounded-lg border border-primary-700/20 p-6", "card-surface p-6"),
    ("bg-surface-100 rounded-lg p-6 border border-primary-700/20", "card-surface p-6"),
    ("bg-surface-100 rounded-lg p-4 border border-primary-700/20", "card-surface p-4"),
    ("bg-surface-100 rounded-lg p-12 border border-primary-700/20", "card-surface p-12"),
    ("bg-surface-100 rounded-lg border border-primary-700/20 divide-y divide-primary-700/10", "card-surface divide-y divide-slate-700/40"),
    ("bg-surface-100 rounded-lg border border-primary-700/20 overflow-hidden", "card-surface overflow-hidden"),
    ("bg-surface-100 rounded-lg border border-primary-700/20", "card-surface"),
    ("bg-surface-100 border border-primary-700/20 rounded-lg", "card-surface"),
    ("bg-surface-100 rounded-lg border-l-4 p-4", "card-surface border-l-4 p-4"),
    ("bg-surface-100 rounded-lg border p-4", "card-surface p-4"),
    ("rounded-lg border border-primary-700/25 bg-surface-100 p-4 max-h-96 overflow-y-auto", "card-surface p-4 max-h-96 overflow-y-auto"),
    ("rounded-lg border border-primary-700/25 bg-surface-100 p-4", "card-surface p-4"),
    ("rounded-lg border border-primary-700/20 bg-surface-100/50 p-4", "card-surface p-4"),
    ("rounded-lg border border-primary-700/20 bg-surface-100 p-4", "card-surface p-4"),
    ("mb-4 p-4 bg-surface-100 border border-primary-700/20 rounded-lg", "mb-4 p-4 card-surface"),
    ("flex-1 bg-surface-100 border border-primary-700/20 rounded-lg p-3", "flex-1 card-surface p-3"),
    ("rounded-lg border border-primary-700/20 bg-surface-50 p-3 flex flex-col gap-2", "card-surface p-3 flex flex-col gap-2"),
    ("bg-surface-200/50 rounded-lg p-3", "rounded-lg p-3 bg-slate-800/40 border border-slate-700/30"),
    ("bg-surface-200/50 rounded", "rounded bg-slate-800/40"),
    ("px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm sm:col-span-2 font-mono text-xs", "input-field text-xs font-mono sm:col-span-2"),
    ("px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm sm:col-span-2", "input-field text-sm sm:col-span-2"),
    ("px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm", "input-field text-sm"),
    ("px-3 py-1.5 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm", "input-field text-sm"),
    ("px-3 py-1.5 bg-surface-50 border border-primary-700/20 rounded text-white text-sm", "input-field text-sm"),
    ("flex-1 max-w-md px-3 py-1.5 bg-surface-50 border border-primary-700/20 rounded text-white text-sm focus:outline-none focus:ring-2 focus:ring-primary-500/50", "input-field flex-1 max-w-md text-sm"),
    ("flex-1 px-3 py-1.5 bg-surface-50 border border-primary-700/20 rounded text-white text-sm", "input-field flex-1 text-sm"),
    ("flex-1 px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm", "input-field flex-1 text-sm"),
    ("w-full px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm", "input-field text-sm"),
    ("block mt-1 px-3 py-1.5 bg-surface-50 border border-primary-700/20 rounded text-sm text-white", "input-field text-sm mt-1 block"),
    ("block mt-1 w-20 px-2 py-1 rounded bg-surface-50 border border-primary-700/20 text-white text-sm", "input-field text-sm w-20 mt-1 block"),
    ("w-full h-64 text-xs font-mono bg-surface-50 border border-primary-700/20 rounded p-2 text-slate-200", "input-field font-mono text-xs h-64 min-h-[16rem] p-2"),
    ("text-xs bg-surface-200 border border-primary-700/30 rounded px-2 py-1 text-white min-w-[200px]", "input-field text-xs min-w-[200px]"),
    ("text-xs bg-surface-200 border border-primary-700/30 rounded px-2 py-1 text-white w-20", "input-field text-xs w-20"),
    ("px-4 py-2 bg-surface-50 text-white rounded-lg hover:bg-surface-100 transition-colors", "btn-secondary"),
    ("px-4 py-1.5 bg-surface-50 text-white rounded hover:bg-surface-100 text-sm", "btn-secondary text-sm"),
    ("px-4 py-1.5 bg-surface-50 text-white text-sm rounded hover:bg-surface-100", "btn-secondary text-sm"),
    ("px-3 py-1 text-xs bg-surface-50 text-slate-300 rounded hover:bg-surface-100 disabled:opacity-40 disabled:cursor-not-allowed transition-colors", "btn-secondary text-xs disabled:opacity-40 disabled:cursor-not-allowed"),
    ("mt-3 px-3 py-1.5 bg-surface-50 text-slate-300 text-sm rounded-md hover:bg-surface-100 transition-colors", "btn-secondary text-sm mt-3"),
    ("px-3 py-2 rounded-lg bg-surface-200 text-white text-sm border border-primary-700/20", "btn-secondary text-sm"),
    ("px-3 py-1.5 rounded-lg bg-surface-200 text-white text-sm border border-primary-700/20 disabled:opacity-50", "btn-secondary text-sm disabled:opacity-50"),
    ("inline-flex items-center gap-2 px-3 py-1.5 text-sm bg-surface-50 hover:bg-surface-200 text-white rounded-lg border border-primary-700/20 disabled:opacity-50", "btn-secondary text-sm disabled:opacity-50"),
    ("px-3 py-1.5 rounded-lg bg-surface-200 text-white text-sm border border-primary-700/20", "btn-secondary text-sm"),
    ("flex items-center gap-1.5 px-2.5 py-1.5 text-xs bg-surface-100 border border-primary-700/20 rounded text-slate-300 hover:text-white hover:bg-surface-50 transition-colors", "btn-secondary text-xs"),
    ("hover:bg-surface-200/50 transition-colors text-left", "table-row-hover transition-colors text-left"),
    ("hover:bg-surface-200/30 transition-colors rounded-lg", "table-row-hover transition-colors rounded-lg"),
    ("hover:bg-surface-200/30 transition-colors", "table-row-hover transition-colors"),
    ("hover:bg-surface-50/30 transition-colors", "table-row-hover transition-colors"),
    ("hover:bg-surface-200/50 transition-colors", "table-row-hover transition-colors"),
    ("hover:bg-surface-100 transition-colors", "hover:bg-slate-700/50 transition-colors"),
    ("hover:bg-surface-50 transition-colors", "hover:bg-slate-700/50 transition-colors"),
    ("hover:text-white hover:bg-surface-100", "hover:text-white hover:bg-slate-700/50"),
    ("text-slate-400 hover:text-white hover:bg-surface-100", "text-slate-400 hover:text-white hover:bg-slate-700/50"),
    ("text-slate-500 hover:text-slate-300 hover:bg-surface-100", "text-slate-500 hover:text-slate-300 hover:bg-slate-700/50"),
    ("border-primary-700/30 text-slate-300 hover:bg-surface-200", "border-primary-700/30 text-slate-300 hover:bg-slate-700/50"),
    ("border-primary-700/30 text-slate-400 hover:bg-surface-100", "border-primary-700/30 text-slate-400 hover:bg-slate-700/50"),
    ("text-slate-400 hover:bg-surface-50 hover:text-slate-200", "text-slate-400 hover:bg-slate-700/50 hover:text-slate-200"),
    ("text-slate-500 hover:bg-surface-50", "text-slate-500 hover:bg-slate-700/50"),
    ("text-slate-500 hover:text-slate-300 hover:bg-surface-100", "text-slate-500 hover:text-slate-300 hover:bg-slate-700/50"),
    ("hover:bg-surface-50 text-slate-400 hover:text-slate-200", "hover:bg-slate-700/50 text-slate-400 hover:text-slate-200"),
    ("hover:bg-surface-100", "hover:bg-slate-700/50"),
    ("hover:bg-surface-50", "hover:bg-slate-700/50"),
    ("hover:bg-surface-200", "hover:bg-slate-700/50"),
    ("hover:bg-surface-150", "hover:bg-slate-700/40"),
    ('<thead className="bg-surface-200/50 text-slate-400 text-left">', "<thead>"),
    ('<thead className="bg-surface-200 text-slate-400 uppercase text-xs">', "<thead>"),
    ('<thead className="bg-surface-50">', "<thead>"),
    ('<tr className="border-b border-primary-700/20 bg-surface-200/50">', '<tr className="border-b border-slate-700/50">'),
    ("bg-surface-200 text-slate-400", "bg-slate-700/50 text-slate-400"),
    ("bg-surface-200 rounded text-slate-300", "bg-slate-700/50 rounded text-slate-300"),
    ("text-xs px-2 py-0.5 bg-surface-200 rounded text-slate-300", "text-xs px-2 py-0.5 bg-slate-700/50 rounded text-slate-300"),
    ("text-xs px-2 py-1 rounded bg-surface-200 text-slate-300", "text-xs px-2 py-1 rounded bg-slate-700/50 text-slate-300"),
    ("text-[10px] px-2 py-0.5 rounded-full bg-surface-200 text-slate-400", "text-[10px] px-2 py-0.5 rounded-full bg-slate-700/50 text-slate-400"),
    ("px-1.5 py-0.5 rounded bg-surface-200 text-slate-400", "px-1.5 py-0.5 rounded bg-slate-700/50 text-slate-400"),
    ("inline-block text-[10px] text-slate-500 mt-1 px-1.5 py-0.5 rounded bg-surface-200/50 uppercase tracking-wider", "table-header inline-block mt-1 px-1.5 py-0.5 rounded bg-slate-700/50"),
    ("text-xs font-mono bg-surface-200/50 text-slate-300 rounded border border-primary-700/10", "text-xs font-mono bg-slate-800/50 text-slate-300 rounded border border-slate-700/30"),
    ("bg-surface-200 rounded-lg p-4", "rounded-lg p-4 bg-slate-900/80 border border-slate-700/50"),
    ("w-full bg-surface-50 rounded-full h-3", "w-full bg-slate-700/50 rounded-full h-3"),
    ("bg-surface-50 rounded p-3", "card-surface p-3"),
    ("rounded border-primary-700/30 bg-surface-50 text-primary-500 focus:ring-primary-500/50", "rounded border-slate-600 bg-slate-900 text-primary-500 focus:ring-primary-500/50"),
    (": \"bg-surface-50 text-slate-400 border-primary-700/20 hover:text-white\"", ': "bg-slate-800/60 text-slate-400 border-slate-600/40 hover:text-white"'),
    ("bg-surface-100 text-slate-500", "bg-slate-800/60 text-slate-500"),
    ("text-slate-400 hover:text-white bg-surface-100 border border-transparent", "text-slate-400 hover:text-white bg-slate-800/60 border border-transparent"),
    ("h-8 w-8 rounded-lg hover:bg-surface-50 flex md:hidden", "h-8 w-8 rounded-lg hover:bg-slate-700/50 flex md:hidden"),
    ("flex items-center gap-3 w-full px-3 py-2.5 rounded-lg text-sm text-red-400 hover:bg-surface-50 transition-colors", "flex items-center gap-3 w-full px-3 py-2.5 rounded-lg text-sm text-red-400 hover:bg-slate-700/50 transition-colors"),
    ("text-slate-500 hover:bg-surface-50", "text-slate-500 hover:bg-slate-700/50"),
    ("bg-surface-300", "shell-canvas"),
    ("bg-surface-100 border-b", "shell-header border-b"),
    ("bg-surface-200 border-primary-700/20", "shell-panel border-primary-700/20"),
    ("nav-steel-dropdown bg-surface-200", "nav-steel-dropdown shell-panel"),
    ("nav-aurora-dropdown bg-surface-200", "nav-aurora-dropdown shell-panel"),
    ("bg-surface-200 border-primary-700/30", "shell-panel border-primary-700/30"),
]

TH_PATTERNS = [
    (
        re.compile(
            r'className="(px-\d+ py-\d+(?:\.\d+)?) text-left text-xs font-medium text-slate-300 uppercase"'
        ),
        r'className="table-header \1 text-left"',
    ),
    (
        re.compile(
            r'className="(px-\d+ py-\d+) text-left text-\[10px\] font-medium text-primary-400/70 uppercase tracking-widest"'
        ),
        r'className="table-header \1 text-left"',
    ),
    (
        re.compile(r'className="(px-\d+ py-\d+)">Permission'),
        r'className="table-header \1">Permission',
    ),
    (
        re.compile(r"<th className=\"(px-4 py-3)\">"),
        lambda m: f'<th className="table-header {m.group(1)}">',
    ),
]

STAT_LABEL = re.compile(
    r'className="text-\[10px\] text-slate-500 uppercase tracking-wider mb-1"'
)
STAT_LABEL_SUB = 'className="table-header mb-1"'


def transform(content: str) -> str:
    for old, new in REPLACEMENTS:
        content = content.replace(old, new)
    content = STAT_LABEL.sub(STAT_LABEL_SUB, content)
    for pattern, repl in TH_PATTERNS:
        content = pattern.sub(repl, content)
    return content


def main() -> None:
    changed = 0
    for path in sorted(SRC.rglob("*")):
        if path.suffix not in {".tsx", ".ts", ".css"}:
            continue
        if "migrate-surface" in path.name:
            continue
        text = path.read_text(encoding="utf-8")
        new = transform(text)
        if new != text:
            path.write_text(new, encoding="utf-8")
            changed += 1
            print(path.relative_to(SRC.parent))
    print(f"Updated {changed} files")


if __name__ == "__main__":
    main()
