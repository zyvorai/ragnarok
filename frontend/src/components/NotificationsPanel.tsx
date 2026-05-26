// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import { Bell, Plus, Trash2 } from "lucide-react";
import {
  createNotificationChannel,
  deleteNotificationChannel,
  getNotificationChannels,
  testNotificationChannel,
} from "@/services/api";
import { useToastStore } from "@/stores/toast";
import type { NotificationChannel } from "@/types";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import EmptyState from "@/components/ui/EmptyState";

export default function NotificationsPanel() {
  const addToast = useToastStore((s) => s.addToast);
  const [channels, setChannels] = useState<NotificationChannel[]>([]);
  const [loading, setLoading] = useState(true);
  const [form, setForm] = useState({
    name: "",
    channel_type: "slack",
    webhook_url: "",
  });

  const load = useCallback(async () => {
    setLoading(true);
    try {
      setChannels(await getNotificationChannels());
    } catch {
      setChannels([]);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    load();
  }, [load]);

  const onCreate = async () => {
    if (!form.name.trim() || !form.webhook_url.trim()) {
      addToast("Name and webhook URL required", "error");
      return;
    }
    try {
      const url = form.webhook_url.trim();
      const config: Record<string, string> =
        form.channel_type === "pagerduty"
          ? { routing_key: url, webhook_url: "https://events.pagerduty.com/v2/enqueue" }
          : form.channel_type === "email"
            ? { to: url, webhook_url: url }
            : { webhook_url: url };
      await createNotificationChannel({
        name: form.name.trim(),
        channel_type: form.channel_type,
        config,
        events: ["incident", "migration_failed", "security"],
      });
      addToast("Channel created", "success");
      setForm({ name: "", channel_type: "slack", webhook_url: "" });
      load();
    } catch {
      addToast("Failed to create channel", "error");
    }
  };

  if (loading) return <LoadingSpinner className="py-6" />;

  return (
    <div className="space-y-4">
      <div className="bg-surface-100 border border-primary-700/20 rounded-lg p-4 space-y-3">
        <h3 className="text-sm font-semibold text-white flex items-center gap-2">
          <Plus className="h-4 w-4 text-primary-400" />
          Add notification channel
        </h3>
        <div className="grid sm:grid-cols-3 gap-3">
          <input
            placeholder="Name"
            value={form.name}
            onChange={(e) => setForm((f) => ({ ...f, name: e.target.value }))}
            className="px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm"
          />
          <select
            value={form.channel_type}
            onChange={(e) => setForm((f) => ({ ...f, channel_type: e.target.value }))}
            className="px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm"
          >
            <option value="slack">Slack</option>
            <option value="webhook">Webhook</option>
            <option value="email">Email</option>
            <option value="pagerduty">PagerDuty</option>
          </select>
          <input
            placeholder={
              form.channel_type === "pagerduty"
                ? "Events API URL (uses PagerDuty v2)"
                : form.channel_type === "email"
                  ? "Email webhook URL (POST JSON)"
                  : "Webhook URL"
            }
            value={form.webhook_url}
            onChange={(e) => setForm((f) => ({ ...f, webhook_url: e.target.value }))}
            className="px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm sm:col-span-1"
          />
        </div>
        <p className="text-xs text-slate-500">
          Slack/webhook: set <code className="text-primary-300">webhook_url</code>. PagerDuty: add{" "}
          <code className="text-primary-300">routing_key</code> in config JSON. Email: set{" "}
          <code className="text-primary-300">to</code> in config.
        </p>
        <button
          type="button"
          onClick={() => void onCreate()}
          className="px-4 py-2 rounded-lg bg-primary-600 text-white text-sm hover:bg-primary-500"
        >
          Save channel
        </button>
      </div>

      {channels.length === 0 ? (
        <EmptyState
          icon={Bell}
          title="No notification channels"
          description="Add Slack or webhook endpoints for incidents, failed migrations, and security alerts."
        />
      ) : (
        <ul className="divide-y divide-primary-700/10 bg-surface-100 border border-primary-700/20 rounded-lg">
          {channels.map((ch) => (
            <li key={ch.id} className="p-4 flex items-center justify-between gap-2">
              <div>
                <p className="text-white font-medium">{ch.name}</p>
                <p className="text-xs text-slate-500">
                  {ch.channel_type} · {ch.events.join(", ")}
                </p>
              </div>
              <button
                type="button"
                onClick={async () => {
                  try {
                    await testNotificationChannel(ch.id);
                    addToast("Test notification sent", "success");
                  } catch {
                    addToast("Test failed", "error");
                  }
                }}
                className="text-primary-400 hover:text-primary-300 p-2 text-xs"
              >
                Test
              </button>
              <button
                type="button"
                onClick={async () => {
                  try {
                    await deleteNotificationChannel(ch.id);
                    addToast("Channel deleted", "success");
                    load();
                  } catch {
                    addToast("Delete failed", "error");
                  }
                }}
                className="text-red-400 hover:text-red-300 p-2"
                aria-label={`Delete ${ch.name}`}
              >
                <Trash2 className="h-4 w-4" />
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
