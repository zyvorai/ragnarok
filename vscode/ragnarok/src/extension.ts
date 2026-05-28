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

interface VmSummary {
  id: string;
  name: string;
  status?: string;
  namespace?: string;
}

interface VmList {
  vms: VmSummary[];
}

class VmTreeItem extends vscode.TreeItem {
  constructor(public readonly vm: VmSummary) {
    super(vm.name, vscode.TreeItemCollapsibleState.None);
    this.description = vm.status ?? "unknown";
    this.contextValue = "ragnarokVm";
    this.tooltip = `${vm.name} (${vm.id})`;
    if (vm.status === "Running") {
      this.iconPath = new vscode.ThemeIcon("debug-start", new vscode.ThemeColor("charts.green"));
    } else if (vm.status === "Stopped") {
      this.iconPath = new vscode.ThemeIcon("debug-stop", new vscode.ThemeColor("charts.red"));
    } else {
      this.iconPath = new vscode.ThemeIcon("vm");
    }
  }
}

class VmTreeProvider implements vscode.TreeDataProvider<VmTreeItem> {
  private _onDidChangeTreeData = new vscode.EventEmitter<VmTreeItem | undefined>();
  readonly onDidChangeTreeData = this._onDidChangeTreeData.event;

  refresh(): void {
    this._onDidChangeTreeData.fire(undefined);
  }

  getTreeItem(element: VmTreeItem): vscode.TreeItem {
    return element;
  }

  async getChildren(): Promise<VmTreeItem[]> {
    try {
      const data = await getJson<VmList>("/vms?limit=50");
      return data.vms.map((vm) => new VmTreeItem(vm));
    } catch {
      return [];
    }
  }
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
  const headers: Record<string, string> = {
    Accept: "application/json",
    "Content-Type": "application/json",
  };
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

async function postJson(path: string, payload: unknown = {}): Promise<void> {
  const res = await fetch(`${apiV1()}${path}`, {
    method: "POST",
    headers: authHeaders(),
    body: JSON.stringify(payload),
  });
  if (!res.ok) {
    throw new Error(`HTTP ${res.status}`);
  }
}

export function activate(context: vscode.ExtensionContext) {
  const vmTree = new VmTreeProvider();
  context.subscriptions.push(
    vscode.window.registerTreeDataProvider("ragnarokVms", vmTree),
    vscode.commands.registerCommand("ragnarok.refreshVms", () => vmTree.refresh()),
  );

  const runVmAction = async (
    vm: VmSummary | undefined,
    action: "start" | "stop",
    title: string,
  ) => {
    if (!vm?.id) {
      vscode.window.showErrorMessage("Select a VM from the Ragnarok tree first.");
      return;
    }
    await vscode.window.withProgress(
      {
        location: vscode.ProgressLocation.Notification,
        title: `${title} ${vm.name}…`,
        cancellable: false,
      },
      async () => {
        if (action === "start") {
          await postJson(`/vms/${encodeURIComponent(vm.id)}/start`);
        } else {
          await postJson(`/vms/${encodeURIComponent(vm.id)}/stop`, { force: false });
        }
        vmTree.refresh();
      },
    );
    vscode.window.showInformationMessage(`${title} requested for ${vm.name}`);
  };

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
    vscode.commands.registerCommand("ragnarok.startVm", (item?: VmTreeItem) =>
      runVmAction(item?.vm, "start", "Starting"),
    ),
    vscode.commands.registerCommand("ragnarok.stopVm", (item?: VmTreeItem) =>
      runVmAction(item?.vm, "stop", "Stopping"),
    ),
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
