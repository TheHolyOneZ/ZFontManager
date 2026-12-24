import { convertFileSrc } from "@tauri-apps/api/core";
import { AnimatePresence, motion } from "motion/react";
import { AlertTriangle, ChevronRight, Lock, Star } from "lucide-react";
import { memo, useEffect, useMemo, useState } from "react";
import { PillToggle } from "../design/primitives/PillToggle";
import { spring, springSnappy, springSoft, staggerDelay } from "../design/springs";
import { useFontCss } from "../lib/fontLoader";
import { useInkPadding } from "../lib/inkFit";
import { buildFamilyMenu } from "../lib/menus";
import { openContextMenu } from "../design/primitives/ContextMenu";
import { activeConflictsFor, conflictsFor, SIZES, useFontStore, type Family } from "../state/fontStore";
import { playStar } from "../lib/sound";
import { formatLabel, previewText, styleGroups, type StyleGroup } from "../lib/familyState";
import { useT } from "../lib/i18n";
import { useInstalledTitle } from "../lib/useInstalledTitle";
import { SelectBox } from "./SelectBox";

export function FormatBadge({
  formats,
  isVariable,
  max,
}: {
  formats: string[];
  isVariable: boolean;
  max?: number;
}) {
  const all = formatLabel(formats, formats.length);
  if (isVariable) {
    return (
      <span className="badge badge-variable" title={all}>
        VAR
      </span>
    );
  }
  return (
    <span className={`badge badge-${formats[0]}`} title={all}>
      {formatLabel(formats, max)}
    </span>
  );
}

function FacePreview({
  group,
  family,
  text,
  size,
  index,
  synthesize,
}: {
  group: StyleGroup;
  family: string;
  text: string;
  size: number;
  index: number;
  synthesize: boolean;
}) {
  const t = useT();
  const face = group.lead;
  const { fontFamily, failed } = useFontCss(face);
  const setStyleActive = useFontStore((s) => s.setStyleActive);
  const sampleSize = Math.min(size, 32);
  const ink = useInkPadding(
    fontFamily,
    text,
    sampleSize,
    1.3,
    face.italic,
    synthesize ? face.weight : undefined,
  );
  return (
    <motion.div
      className="face-row"
      initial={{ opacity: 0, y: 8 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ ...spring, delay: staggerDelay(index) }}
    >
      <span className="face-style">{group.style}</span>
      <AnimatePresence mode="wait">
        {fontFamily ? (
          <motion.span
            key="real"
            className="face-sample"
            style={{
              ...ink,
              fontFamily,
              fontSize: sampleSize,
              fontStyle: face.italic ? "italic" : "normal",

              fontWeight: synthesize ? face.weight : undefined,
            }}
            initial={{ opacity: 0, y: 4 }}
            animate={{ opacity: 1, y: 0 }}
            transition={spring}
          >
            {text}
          </motion.span>
        ) : failed ? (
          <span key="failed" className="face-sample face-failed">
            {t("card.previewUnavailable")}
          </span>
        ) : (
          <motion.span
            key="skeleton"
            className="skeleton face-skeleton"
            exit={{ opacity: 0, transition: { duration: 0.1 } }}
          />
        )}
      </AnimatePresence>
      <span className="face-formats">
        {group.formats.map((fmt) => (
          <span key={fmt} className={`face-fmt ${fmt === "woff" || fmt === "woff2" ? "face-fmt-web" : ""}`}>
            {fmt.toUpperCase()}
          </span>
        ))}
      </span>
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

export const FamilyCard = memo(function FamilyCard({ family }: { family: Family }) {
  const t = useT();
  const installedTitle = useInstalledTitle();
  const sampleText = useFontStore((s) => s.sampleText);
  const previewUppercase = useFontStore((s) => s.previewUppercase);
  const sizeIndex = useFontStore((s) => s.sizeIndex);
  const setFamilyActive = useFontStore((s) => s.setFamilyActive);
  const selectWith = useFontStore((s) => s.selectWith);
  const selected = useFontStore((s) => s.selection.includes(family.name));
  const favorite = useFontStore((s) => s.favorites.includes(family.name));
  const toggleFavorite = useFontStore((s) => s.toggleFavorite);
  const hasActiveConflict = useFontStore((s) => activeConflictsFor(s.fonts).has(family.name));
  const hasDormantConflict = useFontStore((s) => conflictsFor(s.fonts).has(family.name));
  const cover = useFontStore((s) => s.covers[family.name]);
  const collections = useFontStore((s) => s.collections);
  const setNav = useFontStore((s) => s.setNav);
  const inCollections = useMemo(
    () =>
      Object.keys(collections)
        .filter((name) => collections[name]?.includes(family.name))
        .sort((a, b) => a.localeCompare(b)),
    [collections, family.name],
  );
  const expandAll = useFontStore((s) => s.expandStyles);
  const [expanded, setExpanded] = useState(expandAll);
  useEffect(() => setExpanded(expandAll), [expandAll]);

  const size = SIZES[sizeIndex];
  const lead = family.faces.find((f) => f.style === "Regular") ?? family.faces[0];
  const { fontFamily, failed } = useFontCss(lead);
  const text = previewText(sampleText, family.name, previewUppercase);
  const ink = useInkPadding(fontFamily, text, size, 1.15, lead.italic);
  const canExpand = family.styleCount > 1;
  const showStyles = expanded && canExpand;

  return (
    <motion.article
      className={`family-card ${selected ? "card-selected" : ""}`}
      data-family={family.name}
      title={installedTitle(family.installedAt)}
      tabIndex={0}
      role="button"
      aria-label={family.name}
      aria-pressed={selected}
      onClick={(e) => {
        const st = useFontStore.getState();

        if (st.comparePicking) {
          st.togglePick(family.name);
          return;
        }
        const mode = e.ctrlKey || e.metaKey ? "toggle" : e.shiftKey ? "range" : "single";
        selectWith(family.name, mode, st.visibleOrder);
      }}
      onKeyDown={(e) => {
        if (e.key !== "Enter" || e.target !== e.currentTarget) return;
        e.preventDefault();
        selectWith(family.name, "single", useFontStore.getState().visibleOrder);
      }}
      onContextMenu={(e) => openContextMenu(e, buildFamilyMenu(family))}
      whileHover={{ y: -1 }}
      transition={spring}
      layout="position"
    >
      <header className="card-head">
        <SelectBox family={family.name} />
        <FormatBadge formats={family.formats} isVariable={family.isVariable} />
        <span className="card-name">{family.name}</span>
        {canExpand && (
          <motion.button
            className="card-expand"
            aria-label={t(expanded ? "card.collapseStyles" : "card.expandStyles")}
            aria-expanded={expanded}
            onClick={(e) => {
              e.stopPropagation();
              setExpanded((v) => !v);
            }}
            whileHover={{ y: -1 }}
            whileTap={{ scale: 0.94 }}
          >
            <motion.span
              className="chevron"
              animate={{ rotate: expanded ? 90 : 0 }}
              transition={springSnappy}
            >
              <ChevronRight size={13} strokeWidth={1.5} />
            </motion.span>
            <span className="tabular">
              {t("card.stylesCount", { count: family.styleCount })}
            </span>
          </motion.button>
        )}
        <span className="card-spacer" />
        {inCollections.length > 0 && (
          <span className="card-collections">
            {inCollections.slice(0, 2).map((name) => (
              <button
                key={name}
                className="collection-chip"
                title={name}
                aria-label={t("card.openCollection", { name })}
                onClick={(e) => {
                  e.stopPropagation();
                  setNav({ kind: "collection", name });
                }}
              >
                {name}
              </button>
            ))}
            {inCollections.length > 2 && (
              <span className="collection-chip collection-chip-more" title={inCollections.slice(2).join(", ")}>
                +{inCollections.length - 2}
              </span>
            )}
          </span>
        )}
        {hasActiveConflict ? (
          <span
            className="conflict-badge"
            title=""
            aria-label={t("card.conflict")}
          >
            <AlertTriangle size={13} strokeWidth={1.5} />
          </span>
        ) : (
          hasDormantConflict && (
            <span
              className="conflict-badge conflict-badge-dormant"
              title=""
              aria-label={t("card.conflictResolved")}
            >
              <AlertTriangle size={13} strokeWidth={1.5} />
            </span>
          )
        )}
        <motion.button
          className={`star-btn ${favorite ? "star-on" : ""}`}
          aria-label={t(favorite ? "card.unfavorite" : "card.favorite", { name: family.name })}
          aria-pressed={favorite}
          onClick={(e) => {
            e.stopPropagation();
            playStar(!favorite);
            void toggleFavorite(family.name);
          }}
          whileTap={{ scale: 0.85 }}
        >
          <Star size={14} strokeWidth={1.5} />
        </motion.button>
        {family.deactivatable ? (
          <PillToggle
            on={family.active}
            mixed={family.partial}
            onChange={(on) => void setFamilyActive(family.name, on)}
            label={t(family.active ? "card.deactivate" : "card.activate", { name: family.name })}
          />
        ) : family.webOnly ? (
          <span className="face-web" title={t("style.webOnlyHint")}>
            {t("style.webOnly")}
          </span>
        ) : (
          <span className="card-os-lock" title={t("card.osManaged")} aria-label={t("card.osManaged")}>
            <Lock size={11} strokeWidth={1.75} />
            {t("card.osManagedShort")}
          </span>
        )}
      </header>

      <AnimatePresence initial={false}>
        {!showStyles && (
          <motion.div
            key="preview"
            className="card-preview-wrap"
            initial={{ height: 0, opacity: 0 }}
            animate={{ height: "auto", opacity: 1 }}
            exit={{ height: 0, opacity: 0, transition: { ...springSnappy } }}
            transition={springSoft}
          >
            <div className={`card-preview ${cover ? "card-preview-cover" : ""}`} style={{ minHeight: size * 1.35 }}>
              {cover && (
                <img
                  className="card-cover-thumb"
                  src={convertFileSrc(cover)}
                  alt=""
                  draggable={false}
                  loading="lazy"
                  style={{ height: Math.max(44, Math.min(size * 1.35, 88)) }}
                  onError={(e) => (e.currentTarget.style.display = "none")}
                />
              )}
              <AnimatePresence mode="wait">
                {fontFamily ? (
                  <motion.p
                    key="real"
                    className="preview-text"
                    style={{
                      ...ink,
                      fontFamily,
                      fontSize: size,
                      fontStyle: lead.italic ? "italic" : "normal",
                    }}
                    initial={{ opacity: 0, y: 5 }}
                    animate={{ opacity: 1, y: 0 }}
                    transition={spring}
                  >
                    {text}
                  </motion.p>
                ) : failed ? (
                  <p key="failed" className="preview-text preview-failed">
                    {t("card.noPreview")}
                  </p>
                ) : (
                  <motion.span
                    key="skeleton"
                    className="skeleton preview-skeleton"
                    style={{ height: size * 1.1 }}
                    exit={{ opacity: 0, transition: { duration: 0.1 } }}
                  />
                )}
              </AnimatePresence>
            </div>
          </motion.div>
        )}
      </AnimatePresence>

      <AnimatePresence initial={false}>
        {showStyles && (
          <motion.div
            className="card-styles"
            initial={{ height: 0, opacity: 0 }}
            animate={{ height: "auto", opacity: 1 }}
            exit={{ height: 0, opacity: 0, transition: { ...springSnappy } }}
            transition={springSoft}
          >
            {styleGroups(family.faces).map((group, i) => (
              <FacePreview
                key={group.key}
                group={group}
                family={family.name}
                text={text}
                size={size}
                index={i}
                synthesize={family.faces.filter((f) => f.path === group.lead.path).length > 1}
              />
            ))}
          </motion.div>
        )}
      </AnimatePresence>
    </motion.article>
  );
});
