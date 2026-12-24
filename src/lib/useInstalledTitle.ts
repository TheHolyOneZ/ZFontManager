import { useFontStore } from "../state/fontStore";
import { activeLocale, useT } from "./i18n";
import { formatInstallDate } from "./installDate";

export function useInstalledTitle(): (installedAt: number | null) => string | undefined {
  const t = useT();
  const byDate = useFontStore((s) => s.sort === "newest" || s.sort === "oldest");
  return (installedAt) =>
    byDate && installedAt != null
      ? `${t("sort.installed")}: ${formatInstallDate(installedAt, activeLocale())}`
      : undefined;
}
