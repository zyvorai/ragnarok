#!/usr/bin/env python3
"""Second pass: remaining bg-surface-* tokens."""
from __future__ import annotations

from pathlib import Path

SRC = Path(__file__).resolve().parents[1] / "src"

REPLACEMENTS: list[tuple[str, str]] = [
    ("hover:bg-slate-700/50/50", "hover:bg-slate-700/50"),
    ("bg-surface-100 rounded-lg p-8 border border-primary-700/20", "card-surface p-8"),
    ("bg-surface-100 rounded-lg border border-danger/30 p-4", "card-surface border-danger/30 p-4"),
    ("bg-surface-100 rounded-lg p-8 border border-danger", "card-surface p-8 border-danger"),
    ("bg-surface-100 rounded-lg p-8 border border-primary-700/20 text-center", "card-surface p-8 text-center"),
    ("rounded-lg bg-surface-100 p-4 border border-primary-700/20", "card-surface p-4"),
    ("bg-surface-100 border border-primary-700/30 rounded-2xl", "card-surface rounded-2xl"),
    ("bg-surface-50 border-b border-primary-700/30", "border-b border-slate-700/50 bg-slate-900/80"),
    ("bg-surface-50 px-4 py-2 flex items-center justify-between border-b border-primary-700/20", "bg-slate-900/80 px-4 py-2 flex items-center justify-between border-b border-slate-700/50"),
    ("px-3 py-1.5 bg-surface-50 border border-primary-700/20 rounded-lg text-white text-sm focus:outline-none focus:ring-2 focus:ring-primary-500/50", "input-field text-sm"),
    ("flex-1 px-4 py-2 bg-surface-50 border border-primary-700/20 rounded-lg text-white placeholder-slate-400 focus:ring-2 focus:ring-primary-500/50 focus:border-transparent focus:outline-none", "input-field flex-1"),
    ("w-full px-3 py-2 bg-surface-50 border border-primary-700/20 rounded-lg text-white font-mono text-xs", "input-field font-mono text-xs"),
    ("w-full px-3 py-2 bg-surface-50 border border-primary-700/20 rounded-lg text-white text-sm", "input-field text-sm"),
    ("w-full px-3 py-2 bg-surface-50 border border-primary-700/20 rounded text-sm text-white font-mono", "input-field text-sm font-mono"),
    ("w-full px-3 py-2 bg-surface-200 border border-primary-700/20 rounded text-sm text-white", "input-field text-sm"),
    ("w-full px-3 py-2 bg-surface-200 border border-primary-700/25 rounded-lg text-xs font-mono text-slate-200", "input-field text-xs font-mono"),
    ("w-full text-xs bg-surface-200 border border-primary-700/30 rounded px-2 py-1 text-white", "input-field text-xs"),
    ("text-xs bg-surface-200 border border-primary-700/30 rounded px-2 py-1 text-white", "input-field text-xs"),
    ("bg-surface-200 border border-primary-700/20 rounded px-3 py-2 text-sm text-white", "input-field text-sm"),
    ("bg-surface-200 border border-primary-700/20 rounded px-2 py-1.5 text-xs text-white", "input-field text-xs"),
    ("flex-1 bg-surface-200 border border-primary-700/20 rounded px-3 py-1.5 text-sm text-white", "input-field flex-1 text-sm"),
    ("flex-1 bg-surface-200 border border-primary-700/20 rounded px-2 py-1.5 text-xs text-white", "input-field flex-1 text-xs"),
    ("w-32 bg-surface-200 border border-primary-700/20 rounded px-2 py-1.5 text-xs text-white", "input-field text-xs w-32"),
    ("w-16 bg-surface-200 border border-primary-700/20 rounded px-2 py-1 text-sm text-white text-center", "input-field text-sm w-16 text-center"),
    ("px-3 py-2 bg-surface-50 border border-primary-700/25 rounded text-sm text-white", "input-field text-sm"),
    ("px-3 py-1.5 bg-surface-50 text-white rounded text-xs border border-primary-700/20", "btn-secondary text-xs"),
    ("px-3 py-1.5 text-sm bg-surface-50 text-slate-300 rounded border border-primary-700/20", "btn-secondary text-sm"),
    ("px-3 py-1 text-xs bg-surface-50 text-white rounded hover:bg-slate-700/50 transition-colors", "btn-secondary text-xs"),
    ("px-6 py-2 bg-surface-50 text-white rounded-lg hover:bg-slate-700/50 disabled:opacity-50", "btn-secondary disabled:opacity-50"),
    ("flex items-center gap-2 px-4 py-2 bg-surface-50 text-white rounded-lg hover:bg-slate-700/50 disabled:opacity-50 transition-colors", "btn-secondary disabled:opacity-50"),
    ("p-3 bg-surface-50 rounded border border-primary-700/10", "card-surface p-3 border-slate-700/30"),
    ("p-2 bg-surface-50 rounded border border-primary-700/10", "rounded p-2 bg-slate-800/40 border border-slate-700/30"),
    ("p-3 bg-surface-50 rounded border-l-4", "card-surface p-3 border-l-4"),
    ("bg-surface-50 rounded-lg border border-primary-700/10 p-3", "card-surface p-3"),
    ("bg-surface-50 rounded-lg border border-primary-700/10 p-2", "card-surface p-2"),
    ("bg-surface-50 rounded-md px-3 py-2", "card-surface px-3 py-2"),
    ("rounded-lg border border-primary-700/20 bg-surface-50/40 p-4", "card-surface p-4"),
    ("rounded-lg border border-primary-700/25 bg-surface-50/40 p-4 space-y-3", "card-surface p-4 space-y-3"),
    ("space-y-2 bg-surface-50 rounded-lg p-4", "card-surface p-4 space-y-2"),
    ("rounded-lg border border-primary-700/15 bg-surface-50 p-3", "card-surface p-3"),
    ("flex items-center justify-between p-3 bg-surface-50 rounded", "flex items-center justify-between p-3 card-surface"),
    ("flex flex-wrap items-center justify-between gap-2 p-3 bg-surface-50 rounded-lg", "flex flex-wrap items-center justify-between gap-2 p-3 card-surface"),
    ("flex items-center justify-between px-3 py-2 bg-surface-200 rounded-lg", "flex items-center justify-between px-3 py-2 rounded-lg bg-slate-800/40"),
    ("flex items-center gap-2 w-full px-4 py-3 bg-surface-50 hover:bg-slate-700/50 transition-colors text-left", "flex items-center gap-2 w-full px-4 py-3 card-surface table-row-hover transition-colors text-left"),
    ("flex items-center gap-1.5 px-3 py-1.5 text-xs text-slate-400 hover:text-white bg-surface-50 rounded-lg hover:bg-slate-700/50 transition-colors", "btn-secondary text-xs text-slate-400 hover:text-white"),
    ("flex items-center gap-1.5 px-3 py-1.5 bg-surface-100 border border-primary-700/20 text-slate-300 text-xs rounded-md hover:bg-slate-700/50 transition-colors disabled:opacity-50", "btn-secondary text-xs disabled:opacity-50"),
    ("inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs bg-surface-50 border border-primary-700/25 text-slate-300 hover:text-white disabled:opacity-50", "btn-secondary text-xs disabled:opacity-50"),
    ("text-xs border border-primary-700/15 rounded px-2 py-1.5 bg-surface-50", "input-field text-xs"),
    ("text-[11px] px-2 py-0.5 rounded bg-surface-50 border border-primary-700/20 text-slate-400 font-mono", "text-[11px] px-2 py-0.5 rounded bg-slate-800/60 border border-slate-700/40 text-slate-400 font-mono"),
    ("text-[10px] px-1.5 py-0.5 rounded bg-surface-50 text-slate-500", "text-[10px] px-1.5 py-0.5 rounded bg-slate-800/60 text-slate-500"),
    ("text-xs px-1.5 py-0.5 bg-surface-50 text-slate-400 rounded font-mono", "text-xs px-1.5 py-0.5 bg-slate-800/60 text-slate-400 rounded font-mono"),
    ("px-2 py-1 rounded bg-surface-100 border border-primary-700/30 text-slate-300", "px-2 py-1 rounded card-surface text-slate-300"),
    ("span className=\"px-2 py-1 rounded bg-surface-100 border border-primary-700/30 text-slate-300\"", "span className=\"px-2 py-1 rounded card-surface text-slate-300\""),
    ("h-2 bg-surface-200 rounded-full", "h-2 bg-slate-700/50 rounded-full"),
    ("h-1.5 bg-surface-200 rounded-full", "h-1.5 bg-slate-700/50 rounded-full"),
    ("h-2 rounded-full bg-surface-200 overflow-hidden", "h-2 rounded-full bg-slate-700/50 overflow-hidden"),
    ("bg-surface-200 rounded-full", "bg-slate-700/50 rounded-full"),
    ("w-12 h-12 rounded-xl bg-surface-200 flex", "w-12 h-12 rounded-xl bg-slate-800/60 flex"),
    ("flex items-center bg-surface-200 rounded-lg p-0.5", "flex items-center bg-slate-800/60 rounded-lg p-0.5"),
    ("w-full bg-surface-200", "w-full bg-slate-800/40"),
    ("sticky top-0 bg-surface-100", "sticky top-0 shell-header"),
    ("flex flex-wrap items-start justify-between gap-3 px-4 py-3 bg-surface-100", "flex flex-wrap items-start justify-between gap-3 px-4 py-3 table-row-hover"),
    ("flex flex-wrap items-center justify-between gap-2 text-sm border border-primary-700/15 rounded px-2 py-1.5 bg-surface-50", "flex flex-wrap items-center justify-between gap-2 text-sm card-surface px-2 py-1.5"),
    ("flex flex-wrap items-start gap-2 text-xs border border-primary-700/15 rounded px-3 py-2 bg-surface-200/50", "flex flex-wrap items-start gap-2 text-xs card-surface px-3 py-2"),
    ("text-slate-400 border-slate-600/40 bg-surface-200", "text-slate-400 border-slate-600/40 bg-slate-800/60"),
    ("border-slate-600/30 text-slate-400 bg-surface-200", "border-slate-600/30 text-slate-400 bg-slate-800/60"),
    ("pre className=\"text-xs text-slate-400 overflow-x-auto max-h-48 bg-surface-200/50 p-2 rounded\"", "pre className=\"text-xs text-slate-400 overflow-x-auto max-h-48 bg-slate-900/80 border border-slate-700/50 p-2 rounded\""),
    ("rounded border border-primary-700/20 px-2 py-1.5 bg-surface-200/40", "input-field text-xs py-1.5"),
    ("flex-1 text-xs bg-surface-50 border border-primary-700/20 rounded px-2 py-2 text-slate-300 break-all", "flex-1 text-xs input-field py-2 text-slate-300 break-all"),
    ("space-y-2 p-3 border border-primary-700/20 rounded bg-surface-200/50", "card-surface p-3 space-y-2"),
    ("inline-flex items-center gap-2 px-3 py-1.5 text-sm bg-surface-50 hover:bg-slate-700/50 text-white rounded-lg border border-primary-700/20", "btn-secondary text-sm"),
    ("absolute right-0 top-full mt-2 w-56 bg-surface-100 border border-primary-700/30 rounded-xl", "absolute right-0 top-full mt-2 w-56 card-surface rounded-xl"),
    ('return "bg-surface-100 border border-primary-700/30 rounded-xl shadow-2xl p-2"', 'return "card-surface rounded-xl shadow-2xl p-2"'),
    ("isCompleted ? \"bg-success\" : \"bg-surface-50\"", "isCompleted ? \"bg-success\" : \"bg-slate-700/50\""),
    ("isCompleted ? \"bg-success\" : \"bg-surface-200\"", "isCompleted ? \"bg-success\" : \"bg-slate-700/50\""),
    ('let circleColor = "bg-surface-200"', 'let circleColor = "bg-slate-700/50"'),
    (": \"bg-surface-50 text-slate-400\"", ': "bg-slate-800/60 text-slate-400"'),
    ("absolute left-1 top-1 w-4 h-4 rounded-full border-2 border-primary-500 bg-surface-100 flex", "absolute left-1 top-1 w-4 h-4 rounded-full border-2 border-primary-500 card-surface flex"),
    ("p-2 bg-surface-50 rounded border border-primary-700/10 text-center", "card-surface p-2 text-center"),
    ("mt-3 p-3 bg-surface-50 rounded border border-primary-700/10", "mt-3 card-surface p-3"),
]


def main() -> None:
    n = 0
    for path in sorted(SRC.rglob("*")):
        if path.suffix not in {".tsx", ".ts"}:
            continue
        text = path.read_text(encoding="utf-8")
        if "bg-surface" not in text:
            continue
        new = text
        for old, repl in REPLACEMENTS:
            new = new.replace(old, repl)
        if new != text:
            path.write_text(new, encoding="utf-8")
            n += 1
            print(path.relative_to(SRC.parent))
    print(f"Pass 2 updated {n} files")


if __name__ == "__main__":
    main()
