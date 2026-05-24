/** Map app paths to human-readable labels for login banners. */
export function friendlyPathFrom(raw: string, t: (key: string) => string): string {
  const pathname = raw.split("?")[0]?.split("#")[0] ?? raw;
  const map: Record<string, string> = {
    "/": t("nav.dashboard"),
    "/vms": t("nav.vms"),
    "/vms/create": t("vm.create"),
    "/ai": t("nav.ai"),
    "/metrics": t("nav.metrics"),
    "/observability": t("nav.observability"),
    "/settings": t("nav.settings"),
    "/storage": t("nav.storage"),
    "/networks": t("nav.networks"),
    "/security": t("nav.security"),
    "/incidents": t("nav.incidents"),
    "/platform/clusters": t("nav.clusters"),
    "/users": t("nav.users"),
  };
  return map[pathname] ?? pathname;
}
