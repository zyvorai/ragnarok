// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.

import * as vscode from "vscode";

interface Envelope<T> {
  success: boolean;
  data: T;
}

interface PhaseCatalog {
  fromPhase: number;
  toPhase: number;
  shipped: number;
  scaffold: number;
  planned: number;
}

interface VmList {
  vms: Array<{ id: string; name: string; status?: string }>;
}

function apiBase(): string {
  const cfg = vscode.workspace.getConfiguration("ragnarok");
  const base = cfg.get<string>("apiBase") ?? "http://127.0.0.1:5010";
  return base.replace(/\/$/, "");
}

function apiV1(): string {
  return `${apiBase()}/api/v1`;
}

function authHeaders(): Record<string, string> {
  const cfg = vscode.workspace.getConfiguration("ragnarok");
  const token = cfg.get<string>("token") ?? "";
  const headers: Record<string, string> = { Accept: "application/json" };
  if (token) {
    headers.Authorization = `Bearer ${token}`;
  }
  return headers;
}

async function getJson<T>(path: string): Promise<T> {
  const res = await fetch(`${apiV1()}${path}`, { headers: authHeaders() });
  if (!res.ok) {
    throw new Error(`HTTP ${res.status}`);
  }
  const body = (await res.json()) as Envelope<T>;
  return body.data;
}

export function activate(context: vscode.ExtensionContext) {
  context.subscriptions.push(
    vscode.commands.registerCommand("ragnarok.healthCheck", async () => {
      try {
        const res = await fetch(`${apiBase()}/health`);
        if (!res.ok) {
          throw new Error(`HTTP ${res.status}`);
        }
        vscode.window.showInformationMessage("Ragnarok API is healthy");
      } catch (e) {
        const msg = e instanceof Error ? e.message : String(e);
        vscode.window.showErrorMessage(`Ragnarok health check failed: ${msg}`);
      }
    }),
  );

  context.subscriptions.push(
    vscode.commands.registerCommand("ragnarok.openHub", () => {
      const cfg = vscode.workspace.getConfiguration("ragnarok");
      const uiBase = cfg.get<string>("uiBase") ?? "http://127.0.0.1:5173";
      vscode.env.openExternal(vscode.Uri.parse(`${uiBase.replace(/\/$/, "")}/confidential`));
    }),
  );

  context.subscriptions.push(
    vscode.commands.registerCommand("ragnarok.showPhases", async () => {
      try {
        const catalog = await getJson<PhaseCatalog>("/platform/phases");
        const msg = `Phases ${catalog.fromPhase}–${catalog.toPhase}: ${catalog.shipped} shipped, ${catalog.scaffold} scaffold`;
        vscode.window.showInformationMessage(msg);
      } catch (e) {
        const msg = e instanceof Error ? e.message : String(e);
        vscode.window.showErrorMessage(`Phase catalog failed: ${msg}`);
      }
    }),
  );

  context.subscriptions.push(
    vscode.commands.registerCommand("ragnarok.listVms", async () => {
      try {
        const data = await getJson<VmList>("/vms?limit=10");
        const names = data.vms.map((v) => v.name).join(", ") || "(none)";
        vscode.window.showInformationMessage(`VMs: ${names}`);
      } catch (e) {
        const msg = e instanceof Error ? e.message : String(e);
        vscode.window.showErrorMessage(`List VMs failed: ${msg}`);
      }
    }),
  );

  context.subscriptions.push(
    vscode.commands.registerCommand("ragnarok.openIntelligence", () => {
      const cfg = vscode.workspace.getConfiguration("ragnarok");
      const uiBase = cfg.get<string>("uiBase") ?? "http://127.0.0.1:5173";
      vscode.env.openExternal(vscode.Uri.parse(`${uiBase.replace(/\/$/, "")}/intelligence`));
    }),
  );
}

export function deactivate() {}
