type DatedFamily = { name: string; installedAt: number | null };

export function byInstallDate(order: "newest" | "oldest") {
  const direction = order === "newest" ? -1 : 1;
  return (a: DatedFamily, b: DatedFamily) => {
    if (a.installedAt === b.installedAt) return a.name.localeCompare(b.name);
    if (a.installedAt == null) return 1;
    if (b.installedAt == null) return -1;
    return direction * (a.installedAt - b.installedAt);
  };
}

export function formatInstallDate(installedAt: number, locale: string): string {
  return new Date(installedAt).toLocaleString(locale, { dateStyle: "medium", timeStyle: "short" });
}
