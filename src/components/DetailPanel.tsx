import { AnimatePresence, motion } from "motion/react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { AlertTriangle, Copy, Download, ExternalLink, Eye, FolderOpen, GripVertical, ImageOff, ImagePlus, PencilRuler, Plus, RotateCcw, Scale, Star, Trash2, X } from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { PillToggle } from "../design/primitives/PillToggle";
import { panelExit, spring, springSoft } from "../design/springs";
import { useFontCss, formatBytes, pathBasename } from "../lib/fontLoader";
import { type Family, familiesFor, aliasesFor, conflictsFor, activeConflictsFor, useFontStore, GLYPH_SIZE_DEFAULT, GLYPH_SIZE_MAX, GLYPH_SIZE_MIN } from "../state/fontStore";
import { ipc, type FileCheck, type FontFace, type VariationAxis } from "../lib/ipc";
import { fontCopies, removal, type CopyState, type FontConflict, type FontCopy } from "../lib/conflicts";
import { leadFace, previewText, styleGroups, styleKey, type StyleGroup } from "../lib/familyState";
import { toast } from "../design/primitives/Toast";
import { FormatBadge } from "./FamilyCard";
import { InkLine } from "./InkLine";
import { useInkPadding } from "../lib/inkFit";
import { exportFace, exportFamily, openInStudio } from "../lib/menus";
import { confirm } from "@tauri-apps/plugin-dialog";
import { openUrl, revealItemInDir } from "@tauri-apps/plugin-opener";
import { classifyLicense } from "../lib/license";
import { playStar, playTag } from "../lib/sound";
import { activeLocale, t as translate, useT, type TKey } from "../lib/i18n";
import { formatInstallDate } from "../lib/installDate";

function copyName(text: string, what: string) {
  navigator.clipboard
    .writeText(text)
    .then(() => toast.success(translate("toast.copied", { what }), undefined, "tick"))
    .catch((e) => toast.error(translate("toast.couldntCopy"), String(e)));
}

const WATERFALL = [14, 20, 28, 40, 56];

function activeStyles(faces: FontFace[]): { active: number; total: number } {
  const groups = styleGroups(faces).filter((g) => !g.webOnly);
  return { active: groups.filter((g) => g.active).length, total: groups.length };
}

function StyleRow({
  group,
  family,
  selected,
  onSelect,
  synthesize,
}: {
  group: StyleGroup;
  family: string;
  selected: boolean;
  onSelect: () => void;
  synthesize: boolean;
}) {
  const t = useT();
  const face = group.lead;
  const { fontFamily } = useFontCss(face);
  const setStyleActive = useFontStore((s) => s.setStyleActive);
  return (
    <motion.div
      role="button"
      tabIndex={0}
      className={`style-row ${selected ? "style-selected" : ""}`}
      onClick={onSelect}
      onKeyDown={(e) => {
        if (e.target !== e.currentTarget || (e.key !== "Enter" && e.key !== " ")) return;
        e.preventDefault();
        onSelect();
      }}
      aria-pressed={selected}
      whileTap={{ scale: 0.99 }}
    >
      <span
        className="style-name"
        style={{
          fontFamily: fontFamily ?? undefined,
          fontStyle: face.italic ? "italic" : "normal",
          fontWeight: synthesize ? face.weight : undefined,
        }}
      >
        {group.style}
      </span>
      <span className="style-fmt" title={group.webOnly ? t("style.webOnlyHint") : undefined}>
        {group.formats.map((f) => f.toUpperCase()).join(" · ")}
      </span>
      <motion.span
        role="button"
        tabIndex={0}
        className="style-export"
        aria-label={t("detail.exportFace", { family, style: face.style })}
        onClick={(e) => {
          e.stopPropagation();
          void exportFace(face.previewPath ?? face.path, pathBasename(face.path));
        }}
        onKeyDown={(e) => {
          if (e.key === "Enter" || e.key === " ") {
            e.stopPropagation();
            void exportFace(face.previewPath ?? face.path, pathBasename(face.path));
          }
        }}
        whileTap={{ scale: 0.9 }}
      >
        <Download size={13} strokeWidth={1.5} />
      </motion.span>
      {group.deactivatable ? (
        <PillToggle
          on={group.active}
          mixed={group.partial}
          onChange={(on) => void setStyleActive(family, group.key, on)}
          label={t(group.active ? "style.deactivate" : "style.activate", { family, style: group.style })}
        />
      ) : group.webOnly ? (
        <span className="face-web" title={t("style.webOnlyHint")}>
          {t("style.webOnly")}
        </span>
      ) : null}
    </motion.div>
  );
}

const FEATURE_TAGS = [
  "liga",
  "dlig",
  "calt",
  "smcp",
  "c2sc",
  "onum",
  "lnum",
  "tnum",
  "pnum",
  "frac",
  "ordn",
  "sups",
  "subs",
  "zero",
  "salt",
  "swsh",
  "titl",
  "hist",
] as const;

const FEATURE_KEYS = new Map<string, TKey>(
  FEATURE_TAGS.map((tag) => [tag, `feat.${tag}`] as const),
);

const DEFAULT_ON = new Set(["liga", "calt"]);

function featureLabel(tag: string): string | null {
  const key = FEATURE_KEYS.get(tag);
  if (key) return translate(key);
  const ss = /^ss(\d\d)$/.exec(tag);
  if (ss) return translate("feat.stylisticSet", { n: Number(ss[1]) });
  return null;
}

function FeatureChips({
  features,
  overrides,
  onToggle,
  onReset,
}: {
  features: string[];
  overrides: Record<string, boolean>;
  onToggle: (tag: string) => void;
  onReset: () => void;
}) {
  const t = useT();
  const dirty = Object.keys(overrides).length > 0;
  return (
    <div className="feat-wrap">
      <div className="feat-chips">
        {features.map((tag) => {
          const on = overrides[tag] ?? DEFAULT_ON.has(tag);
          return (
            <motion.button
              key={tag}
              className={`feat-chip ${on ? "feat-on" : ""}`}
              aria-pressed={on}
              title={tag}
              onClick={() => onToggle(tag)}
              whileTap={{ scale: 0.96 }}
            >
              {featureLabel(tag)}
            </motion.button>
          );
        })}
      </div>
      {dirty && (
        <button className="feat-reset" onClick={onReset}>
          <RotateCcw size={11} strokeWidth={1.5} /> {t("detail.reset")}
        </button>
      )}
    </div>
  );
}

const AXIS_TAGS = ["wght", "wdth", "slnt", "ital", "opsz", "GRAD"] as const;

const AXIS_KEYS = new Map<string, TKey>(
  AXIS_TAGS.map((tag) => [tag, `axis.${tag}`] as const),
);

function axisName(tag: string): string {
  const key = AXIS_KEYS.get(tag);
  return key ? translate(key) : tag;
}

const SCRIPT_KEYS = new Map<string, TKey>(
  (
    [
      "latin",
      "cyrillic",
      "greek",
      "arabic",
      "hebrew",
      "devanagari",
      "thai",
      "cjk",
      "korean",
      "vietnamese",
    ] as const
  ).map((code) => [code, `script.${code}`] as const),
);

function scriptLabel(code: string): string {
  const key = SCRIPT_KEYS.get(code);
  return key ? translate(key) : code;
}

function AxisSliders({
  axes,
  values,
  onChange,
  onReset,
}: {
  axes: VariationAxis[];
  values: Record<string, number>;
  onChange: (tag: string, v: number) => void;
  onReset: () => void;
}) {
  const t = useT();
  const dirty = axes.some((a) => (values[a.tag] ?? a.default) !== a.default);
  return (
    <div className="axis-list">
      {axes.map((a) => {
        const v = values[a.tag] ?? a.default;
        const fill = a.max > a.min ? ((v - a.min) / (a.max - a.min)) * 100 : 0;
        return (
          <div key={a.tag} className="axis-row" style={{ "--fill": `${fill}%` } as React.CSSProperties}>
            <span className="axis-name">{axisName(a.tag)}</span>
            <input
              type="range"
              min={a.min}
              max={a.max}
              step={(a.max - a.min) / 200 || 1}
              value={v}
              onChange={(e) => onChange(a.tag, Number(e.target.value))}
              aria-label={t("detail.axisAria", { name: axisName(a.tag) })}
            />
            <span className="axis-value tabular">{Math.round(v)}</span>
          </div>
        );
      })}
      {dirty && (
        <button className="detail-heading-action axis-reset" onClick={onReset}>
          <RotateCcw size={11} strokeWidth={1.5} />
          {t("detail.reset")}
        </button>
      )}
    </div>
  );
}

const SPECIMEN_STRIP = "ABCDEFGHIJKLM abcdefghijklm 0123456789 ?!&";
const charsetCache = new Map<string, number[]>();
const GLYPH_LIMIT = 512;

function GlyphMap({
  face,
  fontFamily,
  variation,
}: {
  face: FontFace;
  fontFamily: string | null;
  variation?: string;
}) {
  const t = useT();
  const glyphSize = useFontStore((s) => s.glyphSize);
  const setGlyphSize = useFontStore((s) => s.setGlyphSize);
  const [cps, setCps] = useState<number[] | null>(charsetCache.get(face.id) ?? null);
  const [showAll, setShowAll] = useState(false);

  useEffect(() => {
    const cached = charsetCache.get(face.id);
    if (cached) {
      setCps(cached);
      return;
    }
    setCps(null);
    let alive = true;
    ipc
      .getCharset(face.previewPath ?? face.path, face.faceIndex)
      .then((list) => {
        charsetCache.set(face.id, list);
        if (alive) setCps(list);
      })
      .catch(() => alive && setCps([]));
    return () => {
      alive = false;
    };
  }, [face.id, face.path, face.faceIndex]);

  if (cps === null) {
    return <div className="skeleton glyph-skeleton" />;
  }
  if (cps.length === 0) {
    return <div className="glyph-empty">{t("glyph.none")}</div>;
  }

  const visible = showAll ? cps : cps.slice(0, GLYPH_LIMIT);
  const fill = ((glyphSize - GLYPH_SIZE_MIN) / (GLYPH_SIZE_MAX - GLYPH_SIZE_MIN)) * 100;
  return (
    <>
      <div className="axis-row glyph-zoom" style={{ "--fill": `${fill}%` } as React.CSSProperties}>
        <span className="glyph-zoom-a glyph-zoom-sm" aria-hidden="true">A</span>
        <input
          type="range"
          min={GLYPH_SIZE_MIN}
          max={GLYPH_SIZE_MAX}
          step={4}
          value={glyphSize}
          onChange={(e) => setGlyphSize(Number(e.target.value))}
          onDoubleClick={() => setGlyphSize(GLYPH_SIZE_DEFAULT)}
          aria-label={t("glyph.sizeAria")}
          title={t("glyph.sizeHint")}
        />
        <span className="glyph-zoom-a glyph-zoom-lg" aria-hidden="true">A</span>
        <span className="axis-value tabular">{glyphSize}px</span>
      </div>
      <div
        className="glyph-grid"
        style={{ "--glyph-size": `${glyphSize}px` } as React.CSSProperties}
      >
        {visible.map((cp) => {
          const ch = String.fromCodePoint(cp);
          const hex = cp.toString(16).toUpperCase().padStart(4, "0");
          return (
            <button
              key={cp}
              className="glyph-cell"
              data-cp={`U+${hex}`}
              aria-label={t("glyph.copyAria", { cp: `U+${hex}` })}
              style={{
                fontFamily: fontFamily ?? undefined,
                fontVariationSettings: variation,
              }}
              onClick={() =>
                navigator.clipboard
                  .writeText(ch)
                  .then(() => toast.success(t("glyph.copied", { ch }), `U+${hex}`, "tick"))
                  .catch(() => toast.error(t("toast.couldntCopy")))
              }
            >
              {ch}
            </button>
          );
        })}
      </div>
      {cps.length > GLYPH_LIMIT && !showAll && (
        <button className="glyph-more" onClick={() => setShowAll(true)}>
          {t("glyph.showAll", { count: cps.length })}
        </button>
      )}
    </>
  );
}

function CoverBanner({ family }: { family: string }) {
  const t = useT();
  const cover = useFontStore((s) => s.covers[family]);
  const chooseCover = useFontStore((s) => s.chooseCover);
  const removeCover = useFontStore((s) => s.removeCover);
  const [broken, setBroken] = useState(false);
  useEffect(() => setBroken(false), [cover]);
  if (!cover || broken) return null;
  return (
    <motion.section
      className="detail-cover-banner"
      variants={{ hidden: { opacity: 0, y: 10 }, show: { opacity: 1, y: 0, transition: spring } }}
    >
      <img src={convertFileSrc(cover)} alt="" draggable={false} onError={() => setBroken(true)} />
      <div className="detail-cover-banner-actions">
        <button aria-label={t("cover.change")} title={t("cover.change")} onClick={() => void chooseCover(family)}>
          <ImagePlus size={14} strokeWidth={1.5} />
        </button>
        <button aria-label={t("cover.remove")} title={t("cover.remove")} onClick={() => void removeCover(family)}>
          <ImageOff size={14} strokeWidth={1.5} />
        </button>
      </div>
    </motion.section>
  );
}

function CoverSection({ family }: { family: string }) {
  const t = useT();
  const hasCover = useFontStore((s) => Boolean(s.covers[family]));
  if (hasCover) return null;
  return (
    <motion.section
      variants={{ hidden: { opacity: 0, y: 10 }, show: { opacity: 1, y: 0, transition: spring } }}
    >
      <div className="detail-heading">{t("detail.cover")}</div>
      <CoverEditor family={family} />
    </motion.section>
  );
}

function CoverEditor({ family }: { family: string }) {
  const t = useT();
  const cover = useFontStore((s) => s.covers[family]);
  const chooseCover = useFontStore((s) => s.chooseCover);
  const removeCover = useFontStore((s) => s.removeCover);
  return (
    <div className="detail-cover">
      {cover ? (
        <img className="detail-cover-thumb" src={convertFileSrc(cover)} alt="" draggable={false} />
      ) : (
        <span className="detail-cover-thumb detail-cover-empty">
          <ImageOff size={18} strokeWidth={1.5} />
        </span>
      )}
      <div className="detail-cover-actions">
        <button className="online-chip" onClick={() => void chooseCover(family)}>
          <ImagePlus size={12} strokeWidth={1.5} /> {t(cover ? "cover.change" : "cover.set")}
        </button>
        {cover && (
          <button className="online-chip" onClick={() => void removeCover(family)}>
            {t("cover.remove")}
          </button>
        )}
      </div>
    </div>
  );
}

function NoteEditor({ family }: { family: string }) {
  const t = useT();
  const saved = useFontStore((s) => s.notes[family] ?? "");
  const setFamilyNote = useFontStore((s) => s.setFamilyNote);
  const [draft, setDraft] = useState(saved);
  useEffect(() => setDraft(saved), [family, saved]);

  return (
    <textarea
      className="note-editor"
      value={draft}
      onChange={(e) => setDraft(e.target.value)}
      onBlur={() => draft !== saved && void setFamilyNote(family, draft)}
      placeholder={t("note.placeholder")}
      aria-label={t("note.aria")}
      rows={2}
      spellCheck={false}
    />
  );
}

function LicenseSection({ license, licenseUrl }: { license: string | null; licenseUrl: string | null }) {
  const t = useT();
  const [expanded, setExpanded] = useState(false);
  if (!license && !licenseUrl) return null;
  const cls = classifyLicense(license);
  const label = t(`license.${cls}`);
  return (
    <div className={`license-box license-${cls}`}>
      <div className="license-head">
        <Scale size={13} strokeWidth={1.5} />
        <span className="license-label">{label}</span>
        {licenseUrl && (
          <button
            className="license-link"
            aria-label={t("license.openPage")}
            onClick={() => void openUrl(licenseUrl).catch(() => toast.error(t("toast.couldntOpenLink")))}
          >
            <ExternalLink size={12} strokeWidth={1.5} />
          </button>
        )}
      </div>
      {license && (
        <button className="license-text" onClick={() => setExpanded((v) => !v)}>
          {expanded || license.length <= 180 ? license : `${license.slice(0, 180)}… `}
          {license.length > 180 && (
            <span className="license-more">{t(expanded ? "license.less" : "license.more")}</span>
          )}
        </button>
      )}
      <div className="license-disclaimer">{t("license.disclaimer")}</div>
    </div>
  );
}

function TagEditor({ family, tags }: { family: string; tags: string[] }) {
  const t = useT();
  const setFamilyTags = useFontStore((s) => s.setFamilyTags);
  const [draft, setDraft] = useState("");

  const add = () => {
    const next = draft.trim().toLowerCase();
    if (next && !tags.includes(next)) {
      playTag(true);
      void setFamilyTags(family, [...tags, next]);
    }
    setDraft("");
  };

  return (
    <div className="tag-editor">
      <AnimatePresence>
        {tags.map((tag) => (
          <motion.span
            key={tag}
            className="tag-chip"
            initial={{ opacity: 0, scale: 0.85 }}
            animate={{ opacity: 1, scale: 1 }}
            exit={{ opacity: 0, scale: 0.85 }}
            transition={spring}
            layout
          >
            {tag}
            <button
              aria-label={t("tag.removeAria", { tag })}
              onClick={() => {
                playTag(false);
                void setFamilyTags(family, tags.filter((x) => x !== tag));
              }}
            >
              <X size={11} strokeWidth={1.5} />
            </button>
          </motion.span>
        ))}
      </AnimatePresence>
      <div className="tag-input">
        <input
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && add()}
          placeholder={t("tag.addPlaceholder")}
          aria-label={t("tag.addAria")}
          spellCheck={false}
        />
        <button aria-label={t("tag.addAria")} onClick={add} disabled={!draft.trim()}>
          <Plus size={13} strokeWidth={1.5} />
        </button>
      </div>
    </div>
  );
}

function useFileChecks(conflicts: FontConflict[], fonts: FontFace[]): Map<string, FileCheck> | null | "failed" {
  const [checks, setChecks] = useState<Map<string, FileCheck> | null | "failed">(null);
  const paths = [...new Set(conflicts.flatMap((c) => c.paths))].sort();
  const key = paths.join("\n");
  useEffect(() => {
    if (key === "") return;
    let stale = false;
    ipc
      .checkDuplicates(key.split("\n"))
      .then((list) => {
        if (!stale) setChecks(new Map(list.map((c) => [c.path, c])));
      })
      .catch(() => {
        if (!stale) setChecks("failed");
      });
    return () => {
      stale = true;
    };
  }, [key, fonts]);
  return checks;
}

function ConflictSection({
  conflicts,
  kind,
  family,
  onPreview,
}: {
  conflicts: FontConflict[];
  kind: "conflict" | "duplicate" | "alias";
  family: Family;
  onPreview?: (face: FontFace) => void;
}) {
  const t = useT();
  const fonts = useFontStore((s) => s.fonts);
  const setPreviewFile = useFontStore((s) => s.setPreviewFile);
  const checks = useFileChecks(conflicts, fonts);
  const live = kind === "conflict";

  return (
    <motion.section
      className={`conflict-section${live ? "" : " conflict-section-calm"}`}
      variants={{ hidden: { opacity: 0, y: 10 }, show: { opacity: 1, y: 0, transition: spring } }}
    >
      <div className="conflict-title">
        {live ? <AlertTriangle size={13} strokeWidth={1.5} /> : <Copy size={13} strokeWidth={1.5} />}
        {t(`detail.${kind}Title`)}
      </div>
      <p className="conflict-sub">{t(`detail.${kind}Body`)}</p>
      {conflicts.map((c) => {
        const copies = fontCopies(c.paths, checks);
        const candidates = family.faces.filter((f) => c.paths.includes(f.path));
        const shown = candidates.length > 0 ? leadFace(candidates) : null;
        const choice = new Set(candidates.map((f) => f.path)).size > 1 && copies.some((copy) => copy.state === "different");
        return (
          <div key={c.key} className="conflict-group">
            <span className="conflict-key detail-mono">{c.key}</span>
            {copies.map((copy) => {
              const face = candidates.find((f) => f.path === copy.path);
              const isShown = shown !== null && [copy.path, ...copy.aliases].includes(shown.path);
              return (
                <ConflictFileCard
                  key={copy.path}
                  copy={copy}
                  shown={choice && isShown}
                  onPreview={
                    choice && face && !isShown
                      ? () => {
                          setPreviewFile(copy.path, c.paths);
                          onPreview?.(face);
                        }
                      : undefined
                  }
                />
              );
            })}
          </div>
        );
      })}
    </motion.section>
  );
}

const COPY_LABEL: Partial<Record<CopyState, TKey>> = {
  checking: "detail.copyChecking",
  duplicate: "detail.copyExact",
  different: "detail.copyDifferent",
};

function ConflictFileCard({ copy, shown, onPreview }: { copy: FontCopy; shown: boolean; onPreview?: () => void }) {
  const t = useT();
  const { path } = copy;
  const fonts = useFontStore((s) => s.fonts);
  const setFontFilesActive = useFontStore((s) => s.setFontFilesActive);
  const uninstallFontFile = useFontStore((s) => s.uninstallFontFile);
  const names = [path, ...copy.aliases];
  const faces = fonts.filter((f) => f.path === path);
  const everyFace = fonts.filter((f) => names.includes(f.path));
  const rep = faces[0] ?? null;
  const isSystem = faces.length === 0 || everyFace.some((f) => f.source === "system");
  const isActive = everyFace.some((f) => f.active);
  const canToggle = !isSystem && everyFace.some((f) => f.deactivatable);
  const styles = [...new Set(faces.map((f) => f.style))].join(", ");
  const action = removal(copy, isSystem);
  const stateLabel = COPY_LABEL[copy.state];
  const size = copy.size ?? rep?.fileSize ?? null;
  const sourceLabel =
    rep?.source === "system"
      ? t("detail.systemFont")
      : rep?.source === "managed"
        ? t("detail.sourceManaged")
        : rep?.source === "user"
          ? t("detail.sourceUser")
          : null;

  const deleteCopy = async () => {
    if (!copy.sha256) return;
    const staysOff = isActive && !fonts.some((f) => copy.twins.includes(f.path) && f.active);
    const body = t(copy.inPlace ? "detail.deleteCopyInPlace" : "detail.deleteCopyBody", {
      path,
      kept: copy.twins.join("\n"),
    });
    const goOn = await confirm(staysOff ? `${body}\n\n${t("detail.deleteCopyOff")}` : body, {
      title: t("detail.deleteCopyTitle"),
      kind: "warning",
      okLabel: t(copy.inPlace ? "detail.removeCopy" : "detail.conflictTrash"),
      cancelLabel: t("bulk.cancel"),
    });
    if (goOn) await uninstallFontFile(path, { keep: copy.twins, sha256: copy.sha256 });
  };

  return (
    <div className="conflict-file">
      <button
        className="path-link detail-mono"
        onClick={() =>
          revealItemInDir(path).catch(() => toast.error(t("toast.couldntOpenFileManager")))
        }
        title={path}
      >
        <FolderOpen size={11} strokeWidth={1.5} />
        <span className="conflict-file-name">{pathBasename(path)}</span>
      </button>
      <div className="conflict-file-meta">
        {rep && (
          <span className="conflict-file-family">
            {rep.family}
            {styles ? ` — ${styles}` : ""}
          </span>
        )}
        <span className="conflict-file-badges">
          {shown && <span className="conflict-badge-src conflict-badge-exact">{t("detail.shownInPreview")}</span>}
          {stateLabel && (
            <span className={`conflict-badge-src${copy.state === "duplicate" ? " conflict-badge-exact" : ""}`}>
              {t(stateLabel)}
            </span>
          )}
          {sourceLabel && <span className="conflict-badge-src">{sourceLabel}</span>}
          {size !== null && <span className="conflict-badge-src">{formatBytes(size)}</span>}
        </span>
      </div>
      <span className="conflict-file-path detail-mono">{path}</span>
      {copy.aliases.map((alias) => (
        <span key={alias} className="conflict-file-path detail-mono">
          {t("detail.alsoListedAs", { path: alias })}
        </span>
      ))}
      {copy.sha256 && <span className="conflict-file-path detail-mono">SHA-256 {copy.sha256}</span>}
      {onPreview && (
        <button className="conflict-btn conflict-btn-preview" onClick={onPreview}>
          <Eye size={12} strokeWidth={1.5} />
          {t("detail.useForPreview")}
        </button>
      )}
      {copy.state === "failed" && <span className="conflict-system-note">{t("detail.copyFailed")}</span>}
      {isSystem ? (
        <span className="conflict-system-note">{t("detail.conflictSystemProtected")}</span>
      ) : (
        <div className="conflict-file-row">
          <span className="activate-label">{t(isActive ? "detail.active" : "detail.inactive")}</span>
          <PillToggle
            on={isActive}
            disabled={!canToggle}
            onChange={(on) => void setFontFilesActive(names, on)}
            label={t(isActive ? "card.deactivate" : "card.activate", { name: pathBasename(path) })}
          />
          {action && (
            <button
              className="conflict-btn conflict-btn-trash"
              onClick={() => void (action === "duplicate" ? deleteCopy() : uninstallFontFile(path))}
            >
              <Trash2 size={12} strokeWidth={1.5} />
              {t(action === "duplicate" ? "detail.deleteCopy" : "detail.conflictTrash")}
            </button>
          )}
        </div>
      )}
    </div>
  );
}

export function DetailPanel() {
  const t = useT();
  const selectedFamily = useFontStore((s) => s.selectedFamily);
  const fonts = useFontStore((s) => s.fonts);
  const tags = useFontStore((s) => s.tags);
  const select = useFontStore((s) => s.select);
  const setFamilyActive = useFontStore((s) => s.setFamilyActive);
  const uninstallFamily = useFontStore((s) => s.uninstallFamily);
  const sampleText = useFontStore((s) => s.sampleText);
  const previewUppercase = useFontStore((s) => s.previewUppercase);

  const panelWidth = useFontStore((s) => s.panelWidth);
  const setPanelWidth = useFontStore((s) => s.setPanelWidth);
  const dragging = useRef(false);

  const onResizeDown = useCallback(
    (e: React.PointerEvent) => {
      dragging.current = true;
      (e.target as HTMLElement).setPointerCapture(e.pointerId);
      const onMove = (ev: PointerEvent) => {
        if (dragging.current) setPanelWidth(window.innerWidth - ev.clientX);
      };
      const onUp = () => {
        dragging.current = false;
        window.removeEventListener("pointermove", onMove);
        window.removeEventListener("pointerup", onUp);
      };
      window.addEventListener("pointermove", onMove);
      window.addEventListener("pointerup", onUp);
    },
    [setPanelWidth],
  );

  const family = selectedFamily
    ? familiesFor(fonts, tags).get(selectedFamily) ?? null
    : null;

  const [pickedStyle, setPickedStyle] = useState<string | null>(null);
  const [axisValues, setAxisValues] = useState<Record<string, number>>({});

  const [features, setFeatures] = useState<string[]>([]);
  const [featureOverrides, setFeatureOverrides] = useState<Record<string, boolean>>({});
  useEffect(() => {
    setPickedStyle(null);
    setAxisValues({});
    setFeatureOverrides({});
  }, [selectedFamily]);

  const favorites = useFontStore((s) => s.favorites);
  const toggleFavorite = useFontStore((s) => s.toggleFavorite);

  const lead =
    (family && styleGroups(family.faces).find((g) => g.key === pickedStyle)?.lead) ??
    (family ? leadFace(family.faces) : null);
  const { fontFamily } = useFontCss(lead);
  const text = previewText(sampleText, family?.name ?? "", previewUppercase);
  const heroInk = useInkPadding(fontFamily, "Aa", 56, 1, lead?.italic);
  const stripInk = useInkPadding(fontFamily, SPECIMEN_STRIP, 13, 1.3, lead?.italic);

  useEffect(() => {
    setFeatures([]);
    setFeatureOverrides({});
    if (!lead || lead.format === "woff" || lead.format === "woff2") return;
    let stale = false;
    ipc
      .getFeatures(lead.previewPath ?? lead.path, lead.faceIndex)
      .then((tags) => {
        if (!stale) setFeatures(tags.filter((t) => featureLabel(t) !== null));
      })
      .catch(() => {});
    return () => {
      stale = true;
    };
  }, [lead?.id, lead?.path, lead?.faceIndex, lead?.format]);

  const featureSettings =
    Object.keys(featureOverrides).length > 0
      ? Object.entries(featureOverrides)
          .map(([tag, on]) => `"${tag}" ${on ? 1 : 0}`)
          .join(", ")
      : undefined;
  const favorite = family ? favorites.includes(family.name) : false;
  const conflicts = family ? conflictsFor(fonts).get(family.name) ?? [] : [];
  const aliases = family ? aliasesFor(fonts).get(family.name) ?? [] : [];
  const liveConflict = family ? (activeConflictsFor(fonts).get(family.name) ?? []).length > 0 : false;

  const variation =
    lead && lead.isVariable && Object.keys(axisValues).length > 0
      ? lead.axes
          .map((a) => `"${a.tag}" ${axisValues[a.tag] ?? a.default}`)
          .join(", ")
      : undefined;
  const canUninstall = family?.faces.some((f) => f.source !== "system") ?? false;

  return (
    <AnimatePresence>
      {family && lead && (
        <motion.aside
          className="detail glass-e3"
          style={{ width: panelWidth }}
          initial={{ x: panelWidth, opacity: 0 }}
          animate={{ x: 0, opacity: 1 }}
          exit={{ x: panelWidth, opacity: 0, transition: panelExit }}
          transition={springSoft}
        >
          <div
            className="detail-resize"
            role="separator"
            aria-orientation="vertical"
            aria-label={t("detail.resize")}
            onPointerDown={onResizeDown}
            onDoubleClick={() => setPanelWidth(348)}
          >
            <GripVertical size={12} strokeWidth={1.5} />
          </div>

          <motion.div
            key={family.name}
            className="detail-inner"
            initial="hidden"
            animate="show"
            variants={{ show: { transition: { staggerChildren: 0.04, delayChildren: 0.06 } } }}
          >
            <motion.header
              className="detail-head"
              variants={{ hidden: { opacity: 0, y: 10 }, show: { opacity: 1, y: 0, transition: spring } }}
            >
              <FormatBadge formats={family.formats} isVariable={family.isVariable} />
              <button
                className="detail-title copy-name"
                onClick={() => copyName(family.name, t("copy.familyName"))}
                title={t("detail.copyNameHint")}
              >
                {family.name}
              </button>
              <button
                className="studio-btn"
                aria-label={t("menu.openInStudio")}
                title={t("menu.openInStudio")}
                onClick={() => void openInStudio(family)}
              >
                <PencilRuler size={15} strokeWidth={1.5} />
              </button>
              <motion.button
                className={`star-btn ${favorite ? "star-on" : ""}`}
                aria-label={t(favorite ? "detail.unfavorite" : "detail.favorite")}
                aria-pressed={favorite}
                onClick={() => {
                  playStar(!favorite);
                  void toggleFavorite(family.name);
                }}
                whileTap={{ scale: 0.85 }}
              >
                <Star size={15} strokeWidth={1.5} />
              </motion.button>
              <button className="detail-close" aria-label={t("detail.close")} onClick={() => select(null)}>
                <X size={15} strokeWidth={1.5} />
              </button>
            </motion.header>

            <CoverBanner family={family.name} />

            <motion.section
              className="detail-specimen"
              variants={{ hidden: { opacity: 0, y: 10 }, show: { opacity: 1, y: 0, transition: spring } }}
            >
              <span
                className="specimen-glyphs"
                style={{
                  ...heroInk,
                  fontFamily: fontFamily ?? undefined,
                  fontStyle: lead.italic ? "italic" : "normal",
                  fontVariationSettings: variation,
                }}
              >
                Aa
              </span>
              <span className="specimen-meta">
                <span className="specimen-style">{lead.style}</span>
                <span className="specimen-sub tabular">
                  {t("detail.stylesCount", { count: family.styleCount })} ·{" "}
                  {family.formats.join(" · ").toUpperCase()}
                </span>
              </span>
              <span
                className="specimen-strip"
                aria-hidden="true"
                style={{
                  ...stripInk,
                  paddingTop: 10 + Number(stripInk?.paddingTop ?? 0),
                  fontFamily: fontFamily ?? undefined,
                  fontStyle: lead.italic ? "italic" : "normal",
                  fontVariationSettings: variation,
                  fontFeatureSettings: featureSettings,
                }}
              >
                {SPECIMEN_STRIP}
              </span>
            </motion.section>

            <motion.section
              className="detail-activate"
              variants={{ hidden: { opacity: 0, y: 10 }, show: { opacity: 1, y: 0, transition: spring } }}
            >
              <div>
                <div className="activate-label">
                  {family.partial
                    ? t("detail.partial", activeStyles(family.faces))
                    : t(family.active ? "detail.active" : "detail.inactive")}
                </div>
                <div className="activate-sub">
                  {t(family.deactivatable ? "detail.visibleElsewhere" : family.webOnly ? "style.webOnlyHint" : "detail.systemFont")}
                </div>
              </div>
              <PillToggle
                on={family.active}
                mixed={family.partial}
                disabled={!family.deactivatable}
                onChange={(on) => void setFamilyActive(family.name, on)}
                label={t(family.active ? "card.deactivate" : "card.activate", { name: family.name })}
                size="lg"
              />
            </motion.section>

            <motion.section
              className="detail-waterfall"
              variants={{ hidden: { opacity: 0, y: 10 }, show: { opacity: 1, y: 0, transition: spring } }}
            >
              {WATERFALL.map((px) => (
                <InkLine
                  key={px}
                  className="waterfall-line"
                  fontFamily={fontFamily}
                  text={text}
                  size={px}
                  lineHeight={1.15}
                  italic={lead.italic}
                  style={{
                    fontFamily: fontFamily ?? undefined,
                    fontSize: px,
                    fontStyle: lead.italic ? "italic" : "normal",
                    fontVariationSettings: variation,
                    fontFeatureSettings: featureSettings,
                  }}
                >
                  <span className="waterfall-px tabular">{px}</span>
                  {text}
                </InkLine>
              ))}
            </motion.section>

            {lead.isVariable && lead.axes.length > 0 && (
              <motion.section
                variants={{ hidden: { opacity: 0, y: 10 }, show: { opacity: 1, y: 0, transition: spring } }}
              >
                <div className="detail-heading">{t("detail.variableAxes")}</div>
                <AxisSliders
                  axes={lead.axes}
                  values={axisValues}
                  onChange={(tag, v) => setAxisValues((prev) => ({ ...prev, [tag]: v }))}
                  onReset={() => setAxisValues({})}
                />
              </motion.section>
            )}

            {features.length > 0 && (
              <motion.section
                variants={{ hidden: { opacity: 0, y: 10 }, show: { opacity: 1, y: 0, transition: spring } }}
              >
                <div className="detail-heading">{t("detail.openTypeFeatures")}</div>
                <FeatureChips
                  features={features}
                  overrides={featureOverrides}
                  onToggle={(tag) => {
                    const on = featureOverrides[tag] ?? DEFAULT_ON.has(tag);
                    const next = !on;
                    setFeatureOverrides((prev) => {
                      const copy = { ...prev };
                      if (next === DEFAULT_ON.has(tag)) delete copy[tag];
                      else copy[tag] = next;
                      return copy;
                    });
                  }}
                  onReset={() => setFeatureOverrides({})}
                />
              </motion.section>
            )}

            <motion.section
              className="detail-meta"
              variants={{ hidden: { opacity: 0, y: 10 }, show: { opacity: 1, y: 0, transition: spring } }}
            >
              <dl>
                <dt>{t("detail.styles")}</dt>
                <dd className="tabular">{family.styleCount}</dd>
                <dt>{t("detail.format")}</dt>
                <dd>{family.formats.join(", ").toUpperCase()}</dd>
                {family.classification !== "unknown" && (
                  <>
                    <dt>{t("detail.class")}</dt>
                    <dd>{t(`class.${family.classification}`)}</dd>
                  </>
                )}
                {family.scripts.length > 0 && (
                  <>
                    <dt>{t("detail.scripts")}</dt>
                    <dd>{family.scripts.map(scriptLabel).join(", ")}</dd>
                  </>
                )}
                {family.glyphCount > 0 && (
                  <>
                    <dt>{t("detail.glyphCount")}</dt>
                    <dd className="tabular">{family.glyphCount.toLocaleString()}</dd>
                  </>
                )}
                <dt>{t("detail.fileSize")}</dt>
                <dd className="tabular">{formatBytes(family.totalSize)}</dd>
                {family.installedAt != null && (
                  <>
                    <dt>{t("sort.installed")}</dt>
                    <dd className="tabular">{formatInstallDate(family.installedAt, activeLocale())}</dd>
                  </>
                )}
                {family.foundry && (
                  <>
                    <dt>{t("detail.foundry")}</dt>
                    <dd>{family.foundry}</dd>
                  </>
                )}
                {lead.postscriptName && (
                  <>
                    <dt>{t("detail.postscript")}</dt>
                    <dd>
                      <button
                        className="detail-mono copy-name"
                        onClick={() =>
                          copyName(lead.postscriptName as string, t("copy.postscriptName"))
                        }
                        title={t("detail.copyNameHint")}
                      >
                        {lead.postscriptName}
                      </button>
                    </dd>
                  </>
                )}
                <dt>{t("detail.location")}</dt>
                <dd className="detail-path">
                  <button
                    className="path-link detail-mono"
                    onClick={() =>
                      revealItemInDir(lead.path).catch(() => toast.error(t("toast.couldntOpenFileManager")))
                    }
                    title={lead.path}
                  >
                    <FolderOpen size={11} strokeWidth={1.5} />
                    <span>{lead.path}</span>
                  </button>
                </dd>
                {family.isVariable && lead.axes.length > 0 && (
                  <>
                    <dt>{t("detail.axes")}</dt>
                    <dd>
                      {lead.axes
                        .map((a) => `${a.tag} ${a.min}–${a.max}`)
                        .join(", ")}
                    </dd>
                  </>
                )}
              </dl>
            </motion.section>

            <motion.section
              variants={{ hidden: { opacity: 0, y: 10 }, show: { opacity: 1, y: 0, transition: spring } }}
            >
              <div className="detail-heading detail-heading-row">
                <span>{t("detail.styles")}</span>
                <button
                  className="detail-heading-action"
                  onClick={() => void exportFamily(family)}
                >
                  <Download size={12} strokeWidth={1.5} />
                  {t("detail.exportAll")}
                </button>
              </div>
              <div className="style-list">
                {styleGroups(family.faces).map((group) => (
                  <StyleRow
                    key={group.key}
                    group={group}
                    family={family.name}
                    selected={group.faces.some((f) => f.id === lead?.id)}
                    onSelect={() => setPickedStyle(group.key)}
                    synthesize={family.faces.filter((f) => f.path === group.lead.path).length > 1}
                  />
                ))}
              </div>
            </motion.section>

            {conflicts.length > 0 && (
              <ConflictSection
                key={`names-${family.name}`}
                conflicts={conflicts}
                kind={liveConflict ? "conflict" : "duplicate"}
                family={family}
                onPreview={(face) => setPickedStyle(styleKey(face))}
              />
            )}
            {aliases.length > 0 && (
              <ConflictSection key={`aliases-${family.name}`} conflicts={aliases} kind="alias" family={family} />
            )}

            <motion.section
              variants={{ hidden: { opacity: 0, y: 10 }, show: { opacity: 1, y: 0, transition: spring } }}
            >
              <div className="detail-heading detail-heading-row">
                <span>{t("detail.glyphs")}</span>
                <span className="detail-heading-note">
                  <Copy size={10} strokeWidth={1.5} /> {t("detail.clickToCopy")}
                </span>
              </div>
              <GlyphMap face={lead} fontFamily={fontFamily} variation={variation} />
            </motion.section>

            {(lead.license || lead.licenseUrl) && (
              <motion.section
                variants={{ hidden: { opacity: 0, y: 10 }, show: { opacity: 1, y: 0, transition: spring } }}
              >
                <div className="detail-heading">{t("detail.license")}</div>
                <LicenseSection license={lead.license} licenseUrl={lead.licenseUrl} />
              </motion.section>
            )}

            <motion.section
              variants={{ hidden: { opacity: 0, y: 10 }, show: { opacity: 1, y: 0, transition: spring } }}
            >
              <div className="detail-heading">{t("detail.tags")}</div>
              <TagEditor family={family.name} tags={family.tags} />
            </motion.section>

            <motion.section
              variants={{ hidden: { opacity: 0, y: 10 }, show: { opacity: 1, y: 0, transition: spring } }}
            >
              <div className="detail-heading">{t("detail.notes")}</div>
              <NoteEditor family={family.name} />
            </motion.section>

            <CoverSection family={family.name} />

            {canUninstall && (
              <motion.button
                className="detail-uninstall"
                onClick={() => void uninstallFamily(family.name)}
                variants={{ hidden: { opacity: 0, y: 10 }, show: { opacity: 1, y: 0, transition: spring } }}
                whileHover={{ y: -1 }}
                whileTap={{ scale: 0.97 }}
              >
                <Trash2 size={14} strokeWidth={1.5} />
                {t("detail.moveToTrash")}
              </motion.button>
            )}
          </motion.div>
        </motion.aside>
      )}
    </AnimatePresence>
  );
}
