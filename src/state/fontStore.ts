import { create } from "zustand";
import { listen } from "@tauri-apps/api/event";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import {
  ipc,
  type AdobeApp,
  type AffinityConnection,
  type AppSettings,
  type Classification,
  type Editor,
  type FontFace,
  type FontFormat,
  type InstallMode,
  type NerdFamily,
  type NerdVariant,
  type OnlineFamily,
  type OnlineFamilyDetail,
  type OnlineProgress,
  type ScanProgress,
  type TrashEntry,
} from "../lib/ipc";
import { matchAffinityFonts, type AffinityEvent } from "../lib/affinity";
import { familyActivation, leadFace, markPreferred, pickPreviewFile, pathsToToggle, sortFormats, styleGroups } from "../lib/familyState";
import { sameNames, type FontConflict, type SameNames } from "../lib/conflicts";
import { folderGroups, inFolder } from "../lib/folders";
import { pathBasename } from "../lib/fontLoader";
import { byInstallDate } from "../lib/installDate";
import { editorPath } from "../lib/studio";
import { toast } from "../design/primitives/Toast";
import { setQuickMotion } from "../design/springs";
import { setSoundLevel, type SoundLevel } from "../lib/sound";
import { applyAppearance, applyTheme, type ThemePref } from "../lib/theme";
import { DEFAULT_APPEARANCE, parseAppearance, type Appearance } from "../lib/appearance";
import {
  BROWSE_IDS,
  clampSidebarWidth,
  normalizeOrder,
  SECTION_IDS,
  SIDEBAR_DEFAULT_WIDTH,
  SIDEBAR_IDS,
} from "../lib/sidebarLayout";
import {
  getLocalePref,
  hydrateLocalePref,
  isLocalePref,
  setLocalePref as applyLocalePref,
  t,
  type LocalePref,
} from "../lib/i18n";

export const SIZES = [8, 14, 18, 24, 32, 48, 64, 96] as const;
export const DEFAULT_SIZE_INDEX = 3;
export const GLYPH_SIZE_MIN = 16;
export const GLYPH_SIZE_MAX = 96;
export const GLYPH_SIZE_DEFAULT = 16;

let initStarted = false;

export type ViewMode = "grid" | "list" | "waterfall" | "cards";
export type OnlineSource = "google" | "nerd";
export type MotionPref = "system" | "reduced";
export type TransparencyPref = "full" | "reduced";
export type UiScale = "auto" | number;
export const SORT_MODES = ["name", "styles", "size", "glyphs", "newest", "oldest"] as const;
export type SortMode = (typeof SORT_MODES)[number];
export type SourceFilter = "all" | "system" | "user";

export type Nav =
  | { kind: "library" }
  | { kind: "trash" }
  | { kind: "about" }
  | { kind: "tag"; tag: string }
  | { kind: "collection"; name: string }
  | { kind: "favorites" }
  | { kind: "activated" }
  | { kind: "activatedSession" }
  | { kind: "deactivated" }
  | { kind: "system" }
  | { kind: "lastImported" }
  | { kind: "folder"; path: string }
  | { kind: "online" };

export interface Family {
  name: string;
  faces: FontFace[];
  styleCount: number;
  webOnly: boolean;
  formats: string[];
  isVariable: boolean;
  active: boolean;
  partial: boolean;
  activeCount: number;
  deactivatable: boolean;
  tags: string[];
  totalSize: number;
  installedAt: number | null;
  foundry: string | null;
  classification: Classification;
  scripts: string[];
  features: string[];
  glyphCount: number;
}

interface FontStore {
  phase: "scanning" | "ready" | "error";
  scanProgress: ScanProgress;
  fonts: FontFace[];
  tags: Record<string, string[]>;
  collections: Record<string, string[]>;
  favorites: string[];
  sessionActivated: string[];
  lastImported: string[];
  notes: Record<string, string>;
  covers: Record<string, string>;
  trash: TrashEntry[];
  panelWidth: number;

  selection: string[];

  visibleOrder: string[];

  compare: string[] | null;

  comparePicking: boolean;
  settingsOpen: boolean;
  settingsPage: SettingsPage;
  helpOpen: boolean;
  paletteOpen: boolean;
  settings: AppSettings;
  affinityConnection: AffinityConnection | null;
  onlineFamilies: OnlineFamily[] | null;
  onlineFetchedAt: number | null;
  onlineLoading: boolean;
  onlineError: string | null;
  onlineQuery: string;
  onlineCategory: string | null;
  onlineLicense: string | null;
  onlineVariableOnly: boolean;
  onlineDetail: OnlineFamilyDetail | null;
  onlineDetailLoading: boolean;
  onlinePreviewPath: string | null;
  onlineDownloading: string | null;
  onlineProgress: OnlineProgress | null;
  onlineSource: OnlineSource;
  nerdFamilies: NerdFamily[] | null;
  nerdFetchedAt: number | null;
  nerdRelease: string | null;
  nerdLoading: boolean;
  nerdError: string | null;
  nerdDetail: NerdFamily | null;
  nerdPreviewPath: string | null;

  adobeAvailable: boolean;
  studioAvailable: boolean;
  editors: Editor[];
  editorSuggestion: Editor | null;
  motionPref: MotionPref;
  transparencyPref: TransparencyPref;
  closeToTray: boolean;
  startMinimized: boolean;
  uiScale: UiScale;
  appliedScale: number;
  soundPref: SoundLevel;
  themePref: ThemePref;
  localePref: LocalePref;
  appearance: Appearance;
  sidebarWidth: number;
  sidebarOrder: string[];
  sectionOrder: string[];
  sidebarHidden: string[];

  bulkTagFor: string[] | null;

  onboarded: boolean;

  tourStep: number | null;

  sampleText: string;
  sizeIndex: number;
  viewMode: ViewMode;
  expandStyles: boolean;
  glyphSize: number;
  previewUppercase: boolean;
  previewFiles: string[];
  sort: SortMode;
  search: string;

  classFilter: Classification[];

  scriptFilter: string[];
  formatFilter: FontFormat[];
  featureFilter: string[];
  sourceFilter: SourceFilter;
  charFilter: string;
  charMatches: string[] | null;
  charSearching: boolean;
  collapsedSections: string[];
  variableOnly: boolean;
  toggleableOnly: boolean;
  nav: Nav;
  selectedFamily: string | null;

  pendingCollectionFor: { families: string[]; name: string } | null;

  duplicateReport: { names: string[]; at: number } | null;

  init: () => Promise<void>;
  rescan: () => Promise<boolean>;
  setFamilyActive: (family: string, active: boolean) => Promise<void>;
  setStyleActive: (family: string, key: string, active: boolean) => Promise<void>;
  activateFamilySession: (family: string) => Promise<void>;
  setFontFilesActive: (paths: string[], active: boolean) => Promise<void>;
  uninstallFontFile: (path: string, copy?: { keep: string[]; sha256: string }) => Promise<void>;
  installPaths: (paths: string[], mode: InstallMode, quiet?: boolean) => Promise<string[]>;
  installInto: (paths: string[], collection: string | null) => Promise<void>;
  uninstallFamily: (family: string) => Promise<void>;
  uninstallFamilies: (families: string[]) => Promise<void>;
  restoreTrash: (entryId: string) => Promise<void>;
  deleteTrashEntry: (entryId: string) => Promise<void>;
  emptyTrash: () => Promise<void>;
  setFamilyTags: (family: string, tags: string[]) => Promise<void>;
  createCollection: (name: string) => Promise<void>;
  deleteCollection: (name: string) => Promise<void>;
  renameCollection: (from: string, to: string) => Promise<void>;
  toggleFamilyInCollection: (collection: string, family: string) => Promise<void>;
  toggleFamiliesInCollection: (collection: string, families: string[]) => Promise<void>;
  collectFolder: (dir: string, perSubfolder: boolean) => Promise<void>;
  addToCollections: (groups: Map<string, string[]>) => Promise<boolean>;
  toggleFavorite: (family: string) => Promise<void>;
  setFavorites: (families: string[], favorite: boolean) => Promise<void>;
  setFamilyNote: (family: string, note: string) => Promise<void>;
  setFamiliesActiveBulk: (families: string[], active: boolean) => Promise<void>;
  setFontPathsActive: (paths: string[], active: boolean) => Promise<void>;
  applyFamilyInApp: (family: string, app: AdobeApp) => Promise<void>;
  setPanelWidth: (w: number) => void;
  setAppearance: (next: Appearance, animate?: boolean) => void;
  setSidebarWidth: (w: number) => void;
  setSidebarOrder: (order: string[]) => void;
  setSectionOrder: (order: string[]) => void;
  setSidebarHidden: (id: string, hidden: boolean) => void;
  resetSidebar: () => void;
  selectWith: (family: string, mode: "single" | "toggle" | "range", order: string[]) => void;
  selectAll: () => void;
  toggleSelected: (family: string, range?: boolean) => void;
  openCompare: (families: string[]) => void;
  closeCompare: () => void;
  setComparePicking: (on: boolean) => void;
  togglePick: (family: string) => void;
  setSettingsOpen: (open: boolean, page?: SettingsPage) => void;
  setHelpOpen: (open: boolean) => void;
  setPaletteOpen: (open: boolean) => void;
  updateSettings: (settings: AppSettings) => Promise<void>;
  refreshAffinityConnection: () => Promise<void>;
  loadEditors: () => Promise<void>;
  addEditor: () => Promise<void>;
  addSuggestedEditor: () => Promise<void>;
  updateEditor: (id: string, name: string, args: string) => Promise<void>;
  removeEditor: (id: string) => Promise<void>;
  openInEditor: (editor: Editor, family: Family) => Promise<void>;
  pollAffinityLink: () => Promise<void>;
  loadOnlineCatalogue: (force: boolean) => Promise<void>;
  setOnlineQuery: (q: string) => void;
  setOnlineCategory: (c: string | null) => void;
  setOnlineLicense: (l: string | null) => void;
  setOnlineVariableOnly: (on: boolean) => void;
  openOnlineFamily: (id: string) => Promise<void>;
  closeOnlineFamily: () => void;
  installOnlineFamily: (id: string) => Promise<void>;
  setOnlineSource: (source: OnlineSource) => void;
  loadNerdCatalogue: (force: boolean) => Promise<void>;
  openNerdFamily: (id: string) => Promise<void>;
  closeNerdFamily: () => void;
  installNerdFamily: (id: string, variants: NerdVariant[]) => Promise<void>;
  chooseCover: (family: string) => Promise<void>;
  removeCover: (family: string) => Promise<void>;
  setMotionPref: (pref: MotionPref) => void;
  setTransparencyPref: (pref: TransparencyPref) => void;
  setCloseToTray: (v: boolean) => void;
  setStartMinimized: (v: boolean) => void;
  setUiScale: (scale: UiScale) => void;
  toggleFormat: (f: FontFormat) => void;
  toggleFeature: (tag: string) => void;
  setSourceFilter: (v: SourceFilter) => void;
  setCharFilter: (ch: string) => void;
  toggleSection: (id: string) => void;
  setSoundPref: (pref: SoundLevel) => void;
  setThemePref: (pref: ThemePref) => void;
  setLocalePref: (pref: LocalePref) => void;
  startTour: () => void;
  setTourStep: (step: number) => void;
  endTour: () => void;
  setBulkTagFor: (families: string[] | null) => void;
  applyTagToFamilies: (tag: string, families: string[]) => Promise<void>;
  setDuplicateReport: (r: { names: string[]; at: number } | null) => void;

  setSampleText: (t: string) => void;
  setSizeIndex: (i: number) => void;
  setViewMode: (m: ViewMode) => void;
  setExpandStyles: (on: boolean) => void;
  setGlyphSize: (px: number) => void;
  setPreviewUppercase: (on: boolean) => void;
  setPreviewFile: (path: string, rivals: string[]) => void;
  setSort: (s: SortMode) => void;
  setSearch: (s: string) => void;
  toggleClassFilter: (c: Classification) => void;
  toggleScriptFilter: (s: string) => void;
  setVariableOnly: (on: boolean) => void;
  setToggleableOnly: (on: boolean) => void;
  clearFilters: () => void;
  exportLibraryData: (dest: string) => Promise<void>;
  importLibraryData: (src: string) => Promise<void>;
  setNav: (n: Nav) => void;
  select: (family: string | null) => void;
}

const systemReducedMotion =
  typeof window !== "undefined" && typeof window.matchMedia === "function"
    ? window.matchMedia("(prefers-reduced-motion: reduce)")
    : null;
let currentMotionPref: MotionPref = "system";

function applyMotionPref(pref: MotionPref) {
  currentMotionPref = pref;
  const reduced = pref === "reduced" || Boolean(systemReducedMotion?.matches);
  document.documentElement.dataset.motion = reduced ? "reduced" : pref;
  setQuickMotion(reduced);
}

systemReducedMotion?.addEventListener("change", () => applyMotionPref(currentMotionPref));

function applyTransparencyPref(pref: TransparencyPref) {
  document.documentElement.dataset.transparency = pref;
}

export function clampGlyphSize(px: number): number {
  return Math.round(Math.min(GLYPH_SIZE_MAX, Math.max(GLYPH_SIZE_MIN, px)));
}

export type SettingsPage =
  | "general"
  | "library"
  | "appearance"
  | "sidebar"
  | "connections"
  | "data"
  | "about";

let prefsTimer: ReturnType<typeof setTimeout> | undefined;
function persistPrefs(get: () => FontStore) {
  clearTimeout(prefsTimer);
  prefsTimer = setTimeout(() => {
    const s = get();
    void ipc.setPrefs({
      sampleText: s.sampleText,
      sizeIndex: s.sizeIndex,
      viewMode: s.viewMode,
      expandStyles: s.expandStyles,
      glyphSize: s.glyphSize,
      previewUppercase: s.previewUppercase,
      previewFiles: s.previewFiles,
      sort: s.sort,
      panelWidth: s.panelWidth,
      motionPref: s.motionPref,
      transparencyPref: s.transparencyPref,
      closeToTray: s.closeToTray,
      startMinimized: s.startMinimized,
      uiScale: s.uiScale === "auto" ? null : s.uiScale,
      collapsedSections: s.collapsedSections,
      soundPref: s.soundPref,
      themePref: s.themePref,
      localePref: s.localePref,
      appearance: s.appearance,
      sidebarWidth: s.sidebarWidth,
      sidebarOrder: s.sidebarOrder,
      sectionOrder: s.sectionOrder,
      sidebarHidden: s.sidebarHidden,
      onboarded: s.onboarded,
      lastImported: s.lastImported,
    });
  }, 600);
}

let scanTurn = 0;
let latestScan: Promise<boolean> = Promise.resolve(false);

async function finishLatest(): Promise<boolean> {
  await latestScan;
  return false;
}

async function scan(turn: number): Promise<boolean> {
  const { getState: get, setState: set } = useFontStore;
  set({ phase: "scanning", scanProgress: { done: 0, total: 0 } });
  try {
    const [fonts, tags, collections, favorites, notes, covers, trash] = await Promise.all([
      ipc.scanFonts(),
      ipc.getTags(),
      ipc.getCollections(),
      ipc.getFavorites(),
      ipc.getNotes(),
      ipc.getCovers(),
      ipc.listTrash(),
    ]);
    if (turn !== scanTurn) return finishLatest();
    set({
      fonts: markPreferred(fonts, get().previewFiles),
      tags,
      collections,
      favorites,
      notes,
      covers,
      trash,
      phase: "ready",
    });
    const names = new Set(fonts.map((f) => f.family));
    const keptImported = get().lastImported.filter((n) => names.has(n));
    if (get().charFilter) set({ charMatches: null, charSearching: false });
    if (keptImported.length !== get().lastImported.length) set({ lastImported: keptImported });
    const alive = new Set(fonts.filter((f) => f.active).map((f) => f.family));
    const kept = get().sessionActivated.filter((n) => alive.has(n));
    if (kept.length !== get().sessionActivated.length) set({ sessionActivated: kept });
    return true;
  } catch (e) {
    if (turn !== scanTurn) return finishLatest();
    set({ phase: "error" });
    toast.error(t("toast.couldntScan"), String(e));
    return false;
  }
}

export const useFontStore = create<FontStore>((set, get) => ({
  phase: "scanning",
  scanProgress: { done: 0, total: 0 },
  fonts: [],
  tags: {},
  collections: {},
  favorites: [],
  sessionActivated: [],
  lastImported: [],
  notes: {},
  covers: {},
  trash: [],
  panelWidth: 348,
  appearance: DEFAULT_APPEARANCE,
  sidebarWidth: SIDEBAR_DEFAULT_WIDTH,
  sidebarOrder: [...BROWSE_IDS],
  sectionOrder: [...SECTION_IDS],
  sidebarHidden: [],
  selection: [],
  visibleOrder: [],
  compare: null,
  comparePicking: false,
  settingsOpen: false,
  settingsPage: "general",
  helpOpen: false,
  paletteOpen: false,
  settings: { extraDirs: [], watchEnabled: false, autoActivateImports: false, libraryDir: null, libraryDirEnabled: false, affinityEnabled: false, affinityDeactivateOnQuit: true, onlineFontsEnabled: false, keepStaticStyles: false },
  affinityConnection: null,
  onlineFamilies: null,
  onlineFetchedAt: null,
  onlineLoading: false,
  onlineError: null,
  onlineQuery: "",
  onlineCategory: null,
  onlineLicense: null,
  onlineVariableOnly: false,
  onlineDetail: null,
  onlineDetailLoading: false,
  onlinePreviewPath: null,
  onlineDownloading: null,
  onlineProgress: null,
  onlineSource: "google",
  nerdFamilies: null,
  nerdFetchedAt: null,
  nerdRelease: null,
  nerdLoading: false,
  nerdError: null,
  nerdDetail: null,
  nerdPreviewPath: null,
  adobeAvailable: false,
  studioAvailable: false,
  editors: [],
  editorSuggestion: null,
  motionPref: "system",
  soundPref: "off",
  themePref: "dark",
  transparencyPref: "full",
  closeToTray: false,
  startMinimized: false,
  uiScale: "auto",
  appliedScale: 1,
  localePref: getLocalePref(),
  bulkTagFor: null,
  onboarded: false,
  tourStep: null,

  sampleText: t("preview.defaultSample"),
  sizeIndex: DEFAULT_SIZE_INDEX,
  viewMode: "grid",
  expandStyles: false,
  glyphSize: GLYPH_SIZE_DEFAULT,
  previewUppercase: false,
  previewFiles: [],
  sort: "name",
  search: "",
  classFilter: [],
  scriptFilter: [],
  formatFilter: [],
  featureFilter: [],
  sourceFilter: "all",
  charFilter: "",
  charMatches: null,
  charSearching: false,
  variableOnly: false,
  collapsedSections: [],
  toggleableOnly: false,
  nav: { kind: "library" },
  selectedFamily: null,
  pendingCollectionFor: null,
  duplicateReport: null,

  init: async () => {
    if (initStarted) return;
    initStarted = true;
    await listen<ScanProgress>("scan:progress", (e) => {
      set({ scanProgress: e.payload });
    });
    try {
      const prefs = (await ipc.getPrefs()) ?? {};
      const previewFiles = Array.isArray(prefs.previewFiles)
        ? (prefs.previewFiles as unknown[]).filter((n): n is string => typeof n === "string")
        : [];
      set({
        sampleText: typeof prefs.sampleText === "string" ? prefs.sampleText : get().sampleText,
        sizeIndex: typeof prefs.sizeIndex === "number" ? prefs.sizeIndex : get().sizeIndex,
        viewMode: (["grid", "list", "waterfall", "cards"] as const).includes(
          prefs.viewMode as ViewMode,
        )
          ? (prefs.viewMode as ViewMode)
          : "grid",
        expandStyles: prefs.expandStyles === true,
        glyphSize:
          typeof prefs.glyphSize === "number"
            ? clampGlyphSize(prefs.glyphSize)
            : GLYPH_SIZE_DEFAULT,
        previewUppercase: prefs.previewUppercase === true,
        previewFiles,
        fonts: markPreferred(get().fonts, previewFiles),
        sort: SORT_MODES.includes(prefs.sort as SortMode)
          ? (prefs.sort as SortMode)
          : "name",
        panelWidth:
          typeof prefs.panelWidth === "number"
            ? Math.min(560, Math.max(300, prefs.panelWidth))
            : 348,
        motionPref: prefs.motionPref === "reduced" ? "reduced" : "system",
        transparencyPref: prefs.transparencyPref === "reduced" ? "reduced" : "full",
        closeToTray: prefs.closeToTray === true,
        startMinimized: prefs.startMinimized === true,
        uiScale: typeof prefs.uiScale === "number" ? prefs.uiScale : "auto",
        collapsedSections: Array.isArray(prefs.collapsedSections)
          ? (prefs.collapsedSections as unknown[]).filter((n): n is string => typeof n === "string")
          : [],
        soundPref: (["off", "subtle", "on"] as const).includes(prefs.soundPref as SoundLevel)
          ? (prefs.soundPref as SoundLevel)
          : "off",
        themePref: (["dark", "light", "system"] as const).includes(prefs.themePref as ThemePref)
          ? (prefs.themePref as ThemePref)
          : "dark",
        onboarded: prefs.onboarded === true,
        appearance: parseAppearance(prefs.appearance),
        sidebarWidth:
          typeof prefs.sidebarWidth === "number"
            ? clampSidebarWidth(prefs.sidebarWidth)
            : SIDEBAR_DEFAULT_WIDTH,
        sidebarOrder: normalizeOrder(prefs.sidebarOrder, BROWSE_IDS),
        sectionOrder: normalizeOrder(prefs.sectionOrder, SECTION_IDS),
        sidebarHidden: Array.isArray(prefs.sidebarHidden)
          ? (prefs.sidebarHidden as unknown[]).filter(
              (n): n is string => typeof n === "string" && SIDEBAR_IDS.includes(n),
            )
          : [],
        localePref: isLocalePref(prefs.localePref) ? prefs.localePref : get().localePref,
        lastImported: Array.isArray(prefs.lastImported)
          ? (prefs.lastImported as unknown[]).filter((n): n is string => typeof n === "string")
          : [],
      });
      setSoundLevel(get().soundPref);
      hydrateLocalePref(get().localePref);
    } catch {
    }
    applyAppearance(get().appearance);
    applyTheme(get().themePref);
    applyMotionPref(get().motionPref);
    applyTransparencyPref(get().transparencyPref);
    try {
      const scale = get().uiScale;
      set({ appliedScale: await ipc.setUiScale(scale === "auto" ? null : scale) });
    } catch {
    }
    try {
      set({ settings: await ipc.getSettings() });
    } catch {
    }
    try {
      set({ adobeAvailable: await ipc.adobeAvailable() });
    } catch {
    }
    await get().loadEditors();
    const checkStudio = () =>
      ipc
        .studioAvailable()
        .then((studioAvailable) => set({ studioAvailable }))
        .catch(() => set({ studioAvailable: false }));
    await checkStudio();
    window.addEventListener("focus", () => void checkStudio());
    await listen<string>("studio:reveal", async (e) => {
      const family = e.payload;
      const known = () => get().fonts.some((f) => f.family === family);
      if (!known() && get().phase !== "scanning") await get().rescan();
      if (known()) get().select(family);
    });

    let watchTimer: ReturnType<typeof setTimeout> | undefined;
    await listen("fonts:changed", () => {
      clearTimeout(watchTimer);
      watchTimer = setTimeout(function refresh() {
        if (get().phase === "scanning") {
          watchTimer = setTimeout(refresh, 1500);
          return;
        }
        const before = get().fonts.length;
        void get()
          .rescan()
          .then((done) => {
            const after = get().fonts.length;
            if (done && after !== before) {
              toast.success(
                t("toast.libraryUpdated"),
                after > before
                  ? t("toast.newFontsFound", { count: after - before })
                  : t("toast.fontsRemoved", { count: before - after }),
              );
            }
          });
      }, 1500);
    });
    await listen<AffinityEvent>("affinity:event", (e) => {
      const evt = e.payload;
      if (evt.kind === "needs") {
        const paths = matchAffinityFonts(
          get().fonts,
          evt.docs.flatMap((d) => d.fonts),
        );
        if (paths.length === 0) return;
        void (async () => {
          try {
            const activated = await ipc.affinitySessionActivate(paths);
            if (activated.length === 0) return;
            const titles = [...new Set(evt.docs.map((d) => d.title))].join(", ");
            toast.success(
              t("toast.affinityActivated", { count: activated.length, docs: titles }),
              undefined,
              "activate",
            );
            await get().rescan();
          } catch (err) {
            toast.error(t("toast.affinityError"), String(err));
          }
        })();
      } else if (evt.kind === "deactivated") {
        toast.success(t("toast.affinityDeactivated"), undefined, "activate");
        void get().rescan();
      } else if (evt.kind === "error") {
        toast.error(t("toast.affinityError"), evt.message ?? "");
      }
    });
    await listen<OnlineProgress>("online:progress", (e) => {
      set({ onlineProgress: e.payload });
    });
    void get().rescan();
  },

  rescan: () => {
    latestScan = scan(++scanTurn);
    return latestScan;
  },

  setStyleActive: async (family, key, active) => {
    const fam = familiesFor(get().fonts, get().tags).get(family);
    const group = fam && styleGroups(fam.faces).find((g) => g.key === key);
    if (!group) return;
    const paths = pathsToToggle(group.faces, active);
    if (paths.length === 0) return;
    const touched = new Set(paths);
    const prev = get().fonts;
    set({ fonts: prev.map((f) => (touched.has(f.path) ? { ...f, active } : f)) });
    try {
      await ipc.setFontsActive(paths, active);
    } catch (e) {
      toast.error(t(active ? "toast.couldntActivate" : "toast.couldntDeactivate"), String(e));
      await get().rescan();
    }
  },

  setFamilyActive: async (family, active) => {
    const faces = get().fonts.filter((f) => f.family === family && f.deactivatable);
    const paths = pathsToToggle(faces, active);
    if (paths.length === 0) return;

    const prevSession = get().sessionActivated;
    set({
      fonts: get().fonts.map((f) =>
        f.family === family && f.deactivatable ? { ...f, active } : f,
      ),
      sessionActivated: prevSession.filter((n) => n !== family),
    });
    try {
      await ipc.setFontsActive(paths, active);
    } catch (e) {
      set({ sessionActivated: prevSession });
      toast.error(t(active ? "toast.couldntActivate" : "toast.couldntDeactivate"), String(e));
      await get().rescan();
    }
  },

  activateFamilySession: async (family) => {
    const faces = get().fonts.filter((f) => f.family === family && f.deactivatable);
    const paths = pathsToToggle(faces, true);
    if (paths.length === 0) return;
    set({
      fonts: get().fonts.map((f) =>
        f.family === family && f.deactivatable ? { ...f, active: true } : f,
      ),
    });
    try {
      await ipc.setFontsActiveSession(paths);
      set({ sessionActivated: [...new Set([...get().sessionActivated, family])] });
      toast.success(
        t("toast.activeUntilClose", { family }),
        t("toast.activeUntilCloseSub"),
        "toggle-on",
      );
    } catch (e) {
      toast.error(t("toast.couldntActivate"), String(e));
      await get().rescan();
    }
  },

  setFontFilesActive: async (paths, active) => {
    const files = new Set(paths);
    const faces = get().fonts.filter((f) => files.has(f.path));
    if (faces.length === 0) return;
    if (faces.every((f) => f.source === "system")) {
      toast.error(t("toast.cantUninstallSystem"), t("toast.cantUninstallSystemSub"));
      return;
    }
    const targets = faces.filter((f) => f.deactivatable);
    if (targets.length === 0) return;
    const prevFonts = get().fonts;
    set({
      fonts: prevFonts.map((f) =>
        files.has(f.path) && f.deactivatable ? { ...f, active } : f,
      ),
    });
    try {
      await ipc.setFontsActive([...new Set(targets.map((f) => f.path))], active);
    } catch (e) {
      set({ fonts: prevFonts });
      toast.error(t(active ? "toast.couldntActivate" : "toast.couldntDeactivate"), String(e));
    }
  },

  uninstallFontFile: async (path, copy) => {
    const faces = get().fonts.filter((f) => f.path === path);
    if (faces.length === 0) return;
    if (faces.some((f) => f.source === "system")) {
      toast.error(t("toast.cantUninstallSystem"), t("toast.cantUninstallSystemSub"));
      return;
    }
    const family = faces[0].family;
    const name = copy ? pathBasename(path) : family;
    try {
      const entry = copy
        ? await ipc.uninstallDuplicate(path, family, copy.keep, copy.sha256)
        : await ipc.uninstallFont(path, family);
      const remaining = get().fonts.filter((f) => f.path !== path);
      const familyAlive = remaining.some((f) => f.family === family);
      set({
        fonts: remaining,
        trash: await ipc.listTrash(),
        selectedFamily: !familyAlive && get().selectedFamily === family ? null : get().selectedFamily,
        selection: !familyAlive ? get().selection.filter((f) => f !== family) : get().selection,
        lastImported: !familyAlive
          ? get().lastImported.filter((f) => f !== family)
          : get().lastImported,
      });

      if (!familyAlive) {
        const { tags, favorites, collections } = get();
        if (tags[family]) void get().setFamilyTags(family, []);
        if (favorites.includes(family)) void get().toggleFavorite(family);
        for (const [name, members] of Object.entries(collections)) {
          if (members.includes(family)) {
            const next = members.filter((m) => m !== family);
            set({ collections: { ...get().collections, [name]: next } });
            void ipc.setCollection(name, next);
          }
        }
      }
      toast.success(t("toast.movedToTrash", { family: name }), t("toast.movedToTrashSub"), "trash", {
        label: t("toast.undo"),
        run: () => {
          void (async () => {
            try {
              await ipc.restoreFromTrash(entry.id);
              set({ trash: await ipc.listTrash() });
              await get().rescan();
              toast.success(t("toast.restoredFamily", { family: name }), undefined, "restore");
            } catch (e) {
              toast.error(t("toast.couldntRestore"), String(e));
            }
          })();
        },
      });
    } catch (e) {
      toast.error(t("toast.couldntMoveToTrash"), String(e));
      if (copy) await get().rescan();
    }
  },

  installPaths: async (paths, mode, quiet = false) => {
    try {
      const dupKeyOf = (f: { postscriptName: string | null; family: string; style: string }) =>
        f.postscriptName ?? `${f.family} ${f.style}`;
      const existing = get().fonts.map(dupKeyOf);
      const result = await ipc.installFonts(paths, existing, mode);
      if (result.skippedStatic.length > 0) {
        toast.info(t("toast.staticSkipped", { count: result.skippedStatic.length }), t("toast.staticSkippedSub"));
      }
      if (quiet) {
        if (result.installed.length > 0) {
          set({
            fonts: [...get().fonts, ...result.installed],
            lastImported: [...new Set(result.installed.map((f) => f.family))],
          });
          persistPrefs(get);
        }
        for (const err of result.errors) toast.error(t("toast.installFailed"), err);
        return result.families;
      }
      if (result.installed.length > 0) {
        const families = [...new Set(result.installed.map((f) => f.family))];
        set({ fonts: [...get().fonts, ...result.installed], lastImported: families });
        persistPrefs(get);
        const folders = new Map(result.folders.map((g) => [g.name, g.families]));
        toast.success(
          families.length === 1
            ? t("toast.installedOne", { name: families[0] })
            : t("toast.installedMany", { count: families.length }),
          folders.size > 0 ? shortList([...folders.keys()]) : undefined,
          "install",
          folders.size > 0
            ? {
                label: t("toast.foldersToCollections"),
                run: () =>
                  void get()
                    .addToCollections(folders)
                    .then(
                      (ok) =>
                        ok &&
                        toast.success(
                          t("toast.subfoldersCollected", { count: folders.size }),
                          shortList([...folders.keys()]),
                        ),
                    ),
              }
            : undefined,
        );
      }
      for (const err of result.errors) toast.error(t("toast.installFailed"), err);
      if (
        result.installed.length === 0 &&
        result.errors.length === 0 &&
        result.duplicates.length === 0
      ) {
        toast.error(t("toast.nothingToInstall"), t("toast.nothingToInstallSub"));
      }
      if (result.duplicates.length > 0) {
        set({
          duplicateReport: { names: [...result.duplicates], at: Date.now() },
        });
      }
      return result.families;
    } catch (e) {
      toast.error(t("toast.installFailed"), String(e));
      return [];
    }
  },

  installInto: async (paths, collection) => {
    const families = await get().installPaths(paths, "link", true);
    if (families.length === 0) {
      toast.error(t("toast.nothingToInstall"), t("toast.nothingToInstallSub"));
      return;
    }
    if (collection === null) {
      const base = (paths[0] ?? "").replace(/[\\/]+$/, "").split(/[\\/]/).pop() ?? "";
      const name = base.replace(/\.(zip|ttf|otf|ttc|otc|woff2?|dfont)$/i, "");
      set({ pendingCollectionFor: { families, name } });
      return;
    }
    const ok = await get().addToCollections(new Map([[collection, families]]));
    if (ok) {
      toast.success(
        t("toast.addedToCollection", { count: families.length, name: collection }),
        shortList(families),
        undefined,
        { label: t("toast.openCollection"), run: () => get().setNav({ kind: "collection", name: collection }) },
      );
    }
  },

  uninstallFamily: (family) => get().uninstallFamilies([family]),

  uninstallFamilies: async (families) => {
    const wanted = [...new Set(families)];
    const targets = wanted
      .map((family) => ({
        family,
        paths: [
          ...new Set(
            get()
              .fonts.filter((f) => f.family === family && f.source !== "system")
              .map((f) => f.path),
          ),
        ],
      }))
      .filter((x) => x.paths.length > 0);
    if (targets.length === 0) {
      toast.error(t("toast.cantUninstallSystem"), t("toast.cantUninstallSystemSub"));
      return;
    }
    const entryIds: string[] = [];
    const gonePaths = new Set<string>();
    let failure: string | null = null;
    for (const { family, paths } of targets) {
      for (const path of paths) {
        if (gonePaths.has(path)) continue;
        try {
          entryIds.push((await ipc.uninstallFont(path, family)).id);
          gonePaths.add(path);
        } catch (e) {
          failure = String(e);
        }
      }
    }
    if (failure) toast.error(t("toast.couldntMoveToTrash"), failure);
    if (gonePaths.size === 0) return;

    const nextFonts = get().fonts.filter((f) => !gonePaths.has(f.path));
    const alive = new Set(nextFonts.map((f) => f.family));
    const gone = targets.map((x) => x.family).filter((f) => !alive.has(f));
    const goneSet = new Set(gone);
    let trash = get().trash;
    try {
      trash = await ipc.listTrash();
    } catch {}
    const selectedFamily = get().selectedFamily;
    set({
      fonts: nextFonts,
      trash,
      selectedFamily: selectedFamily && goneSet.has(selectedFamily) ? null : selectedFamily,
      selection: get().selection.filter((f) => !goneSet.has(f)),
      lastImported: get().lastImported.filter((f) => !goneSet.has(f)),
    });

    for (const family of gone) {
      if (get().tags[family]) void get().setFamilyTags(family, []);
    }
    void get().setFavorites(gone, false);
    for (const [name, members] of Object.entries(get().collections)) {
      const next = members.filter((m) => !goneSet.has(m));
      if (next.length !== members.length) {
        set({ collections: { ...get().collections, [name]: next } });
        void ipc.setCollection(name, next);
      }
    }

    const moved = targets
      .filter((x) => x.paths.some((p) => gonePaths.has(p)))
      .map((x) => x.family);
    const single = moved.length === 1 ? moved[0] : null;
    const count = moved.length;
    toast.success(
      single ? t("toast.movedToTrash", { family: single }) : t("toast.movedCountToTrash", { count }),
      t("toast.movedToTrashSub"),
      "trash",
      {
        label: t("toast.undo"),
        run: () => {
          void (async () => {
            try {
              for (const id of entryIds) await ipc.restoreFromTrash(id);
              set({ trash: await ipc.listTrash() });
              await get().rescan();
              toast.success(
                single
                  ? t("toast.restoredFamily", { family: single })
                  : t("toast.restoredCount", { count }),
                undefined,
                "restore",
              );
            } catch (e) {
              toast.error(t("toast.couldntRestore"), String(e));
            }
          })();
        },
      },
    );
  },

  restoreTrash: async (entryId) => {
    try {
      await ipc.restoreFromTrash(entryId);
      set({ trash: await ipc.listTrash() });
      await get().rescan();
      toast.success(t("toast.fontRestored"), undefined, "restore");
    } catch (e) {
      toast.error(t("toast.couldntRestore"), String(e));
    }
  },

  deleteTrashEntry: async (entryId) => {
    try {
      await ipc.deleteTrashEntry(entryId);
      set({ trash: await ipc.listTrash() });
    } catch (e) {
      toast.error(t("toast.couldntDelete"), String(e));
    }
  },

  emptyTrash: async () => {
    try {
      await ipc.emptyTrash();
      set({ trash: [] });
      toast.success(t("toast.trashEmptied"), undefined, "trash-empty");
    } catch (e) {
      toast.error(t("toast.couldntEmptyTrash"), String(e));
    }
  },

  setFamilyTags: async (family, tags) => {
    const prev = get().tags;
    const next = { ...prev };
    if (tags.length === 0) delete next[family];
    else next[family] = tags;
    set({ tags: next });
    try {
      await ipc.setTags(family, tags);
    } catch (e) {
      set({ tags: prev });
      toast.error(t("toast.couldntSaveTags"), String(e));
    }
  },

  createCollection: async (name) => {
    const clean = name.trim();
    if (!clean) return;
    if (get().collections[clean]) {
      const pending = get().pendingCollectionFor?.families ?? [];
      if (pending.length > 0) {
        set({ pendingCollectionFor: null });
        if (await get().addToCollections(new Map([[clean, pending]]))) {
          toast.success(t("toast.addedToCollection", { count: pending.length, name: clean }), shortList(pending));
        }
        return;
      }
      toast.error(t("toast.collectionExists"), t("toast.collectionExistsSub", { name: clean }));
      return;
    }
    const prev = get().collections;
    const families = get().pendingCollectionFor?.families ?? [];
    set({
      collections: { ...prev, [clean]: families },
      pendingCollectionFor: null,
    });
    try {
      await ipc.setCollection(clean, families);
      toast.success(
        t("toast.createdCollection", { name: clean }),
        families.length === 1
          ? t("toast.familyAdded", { name: families[0] })
          : families.length > 1
            ? t("toast.familiesAdded", { count: families.length })
            : t("toast.rightClickToAdd"),
      );
    } catch (e) {
      set({ collections: prev });
      toast.error(t("toast.couldntCreateCollection"), String(e));
    }
  },

  deleteCollection: async (name) => {
    const prev = get().collections;
    const next = { ...prev };
    delete next[name];
    const nav = get().nav;
    set({
      collections: next,
      nav: nav.kind === "collection" && nav.name === name ? { kind: "library" } : nav,
    });
    try {
      await ipc.deleteCollection(name);
    } catch (e) {
      set({ collections: prev });
      toast.error(t("toast.couldntDeleteCollection"), String(e));
    }
  },

  renameCollection: async (from, to) => {
    const clean = to.trim();
    if (!clean || clean === from) return;
    const prev = get().collections;
    if (prev[clean]) {
      toast.error(t("toast.nameTaken"), t("toast.nameTakenSub", { name: clean }));
      return;
    }
    const next = { ...prev, [clean]: prev[from] ?? [] };
    delete next[from];
    const nav = get().nav;
    set({
      collections: next,
      nav:
        nav.kind === "collection" && nav.name === from
          ? { kind: "collection", name: clean }
          : nav,
    });
    try {
      await ipc.renameCollection(from, clean);
    } catch (e) {
      set({ collections: prev });
      toast.error(t("toast.couldntRenameCollection"), String(e));
    }
  },

  toggleFamilyInCollection: async (collection, family) => {
    const prev = get().collections;
    const current = prev[collection] ?? [];
    const families = current.includes(family)
      ? current.filter((f) => f !== family)
      : [...current, family];
    set({ collections: { ...prev, [collection]: families } });
    try {
      await ipc.setCollection(collection, families);
    } catch (e) {
      set({ collections: prev });
      toast.error(t("toast.couldntUpdateCollection"), String(e));
    }
  },

  toggleFamiliesInCollection: async (collection, names) => {
    const prev = get().collections;
    const current = prev[collection] ?? [];
    const families = names.every((f) => current.includes(f))
      ? current.filter((f) => !names.includes(f))
      : [...new Set([...current, ...names])];
    set({ collections: { ...prev, [collection]: families } });
    try {
      await ipc.setCollection(collection, families);
    } catch (e) {
      set({ collections: { ...get().collections, [collection]: current } });
      toast.error(t("toast.couldntUpdateCollection"), String(e));
    }
  },

  collectFolder: async (dir, perSubfolder) => {
    const s = get();
    const groups = folderGroups([...familiesFor(s.fonts, s.tags).values()], dir, perSubfolder);
    if (groups.size === 0) {
      toast.error(t(perSubfolder ? "toast.noSubfolderFonts" : "toast.noFontsInFolder"));
      return;
    }
    if (!(await get().addToCollections(groups))) return;
    if (perSubfolder) {
      toast.success(t("toast.subfoldersCollected", { count: groups.size }), shortList([...groups.keys()]));
    } else {
      const [[name, families]] = [...groups.entries()];
      toast.success(t("toast.folderCollected", { count: families.length, name }));
    }
  },

  addToCollections: async (groups) => {
    const prev = get().collections;
    const next = { ...prev };
    for (const [name, families] of groups) {
      next[name] = [...new Set([...(prev[name] ?? []), ...families])];
    }
    set({ collections: next });
    try {
      for (const name of groups.keys()) await ipc.setCollection(name, next[name]);
      return true;
    } catch (e) {
      set({ collections: prev });
      toast.error(t("toast.couldntUpdateCollection"), String(e));
      return false;
    }
  },

  chooseCover: async (family) => {
    const picked = await openDialog({
      multiple: false,
      directory: false,
      title: t("cover.pickTitle", { name: family }),
      filters: [{ name: t("cover.images"), extensions: ["png", "jpg", "jpeg", "webp", "gif", "bmp"] }],
    });
    if (typeof picked !== "string") return;
    try {
      const path = await ipc.setCover(family, picked);
      set({ covers: { ...get().covers, [family]: path } });
      toast.success(
        t("toast.coverSet", { name: family }),
        t("toast.coverSetSub"),
        undefined,
        get().viewMode === "cards"
          ? undefined
          : { label: t("toast.showCards"), run: () => get().setViewMode("cards") },
      );
    } catch (e) {
      toast.error(t("toast.couldntSetCover"), String(e));
    }
  },

  removeCover: async (family) => {
    const prev = get().covers;
    if (!prev[family]) return;
    const next = { ...prev };
    delete next[family];
    set({ covers: next });
    try {
      await ipc.removeCover(family);
    } catch (e) {
      set({ covers: prev });
      toast.error(t("toast.couldntSetCover"), String(e));
    }
  },

  toggleFavorite: async (family) => {
    const prev = get().favorites;
    const favorite = !prev.includes(family);
    set({ favorites: favorite ? [...prev, family] : prev.filter((f) => f !== family) });
    try {
      await ipc.setFavorite(family, favorite);
    } catch (e) {
      set({ favorites: prev });
      toast.error(t("toast.couldntUpdateFavorites"), String(e));
    }
  },

  setFavorites: async (families, favorite) => {
    const prev = get().favorites;
    const changing = [...new Set(families)].filter((f) => prev.includes(f) !== favorite);
    if (changing.length === 0) return;
    const changingSet = new Set(changing);
    set({
      favorites: favorite ? [...prev, ...changing] : prev.filter((f) => !changingSet.has(f)),
    });
    try {
      for (const family of changing) await ipc.setFavorite(family, favorite);
    } catch (e) {
      set({ favorites: prev });
      toast.error(t("toast.couldntUpdateFavorites"), String(e));
    }
  },

  setFamilyNote: async (family, note) => {
    const prev = get().notes;
    const next = { ...prev };
    if (note.trim()) next[family] = note;
    else delete next[family];
    set({ notes: next });
    try {
      await ipc.setNote(family, note);
    } catch (e) {
      set({ notes: prev });
      toast.error(t("toast.couldntSaveNote"), String(e));
    }
  },

  setFamiliesActiveBulk: async (families, active) => {
    const names = new Set(families);
    const targets = get().fonts.filter((f) => names.has(f.family));
    const paths = pathsToToggle(targets, active);
    if (paths.length === 0) return;
    const touched = new Set(paths);
    const affected = new Set(targets.filter((f) => touched.has(f.path)).map((f) => f.family));
    const prevSession = get().sessionActivated;
    set({
      fonts: get().fonts.map((f) => (touched.has(f.path) ? { ...f, active } : f)),
      sessionActivated: prevSession.filter((n) => !affected.has(n)),
    });
    try {
      await ipc.setFontsActive(paths, active);
      toast.success(
        t(active ? "toast.activatedCount" : "toast.deactivatedCount", {
          count: affected.size,
        }),
        t("toast.restartAppsSub"),
        undefined,
        { label: t("toast.undo"), run: () => void get().setFontPathsActive(paths, !active) },
      );
    } catch (e) {
      set({ sessionActivated: prevSession });
      toast.error(t("toast.bulkUpdateFailed"), String(e));
      await get().rescan();
    }
  },

  setFontPathsActive: async (paths, active) => {
    const touched = new Set(paths);
    set({
      fonts: get().fonts.map((f) =>
        touched.has(f.path) && f.deactivatable ? { ...f, active } : f,
      ),
    });
    try {
      await ipc.setFontsActive(paths, active);
    } catch (e) {
      toast.error(t("toast.bulkUpdateFailed"), String(e));
      await get().rescan();
    }
  },

  applyFamilyInApp: async (family, app) => {
    const appName = t(`adobe.${app}`);
    const fam = familiesFor(get().fonts, get().tags).get(family);
    if (!fam) return;
    const lead = leadFace(fam.faces);
    if (!lead.postscriptName) {
      toast.error(t("toast.noPostScriptName"), t("toast.noPostScriptNameSub", { app: appName }));
      return;
    }

    if (!fam.active) {
      if (!fam.deactivatable) return;
      await get().activateFamilySession(family);
      if (!familiesFor(get().fonts, get().tags).get(family)?.active) return;
      await new Promise((r) => setTimeout(r, 600));
    }
    try {
      const outcome = await ipc.applyFontInApp(app, lead.postscriptName, family);
      if (outcome.startsWith("applied:")) {
        const count = Number(outcome.slice("applied:".length)) || 1;
        toast.success(
          t("toast.appliedInApp", { family, app: appName }),
          t("toast.appliedLayers", { count }),
          "success",
        );
      } else if (outcome === "created") {
        toast.success(
          t("toast.createdInApp", { app: appName }),
          t("toast.createdInAppSub", { family }),
          "success",
        );
      } else if (outcome === "not-running") {
        toast.error(t("toast.appNotRunning", { app: appName }), t("toast.appNotRunningSub"));
      } else if (outcome === "no-document") {
        toast.error(t("toast.noDocumentInApp", { app: appName }), t("toast.noDocumentInAppSub"));
      } else if (outcome === "font-not-found") {
        toast.error(
          t("toast.fontUnknownToApp", { app: appName, family }),
          t("toast.fontUnknownToAppSub"),
        );
      } else {
        toast.error(t("toast.couldntApplyIn", { app: appName }), outcome);
      }
    } catch (e) {
      toast.error(t("toast.couldntApplyIn", { app: appName }), String(e));
    }
  },

  selectWith: (family, mode, order) => {
    const { selection, selectedFamily } = get();
    if (mode === "single" && selectedFamily === family && selection.length <= 1) {
      set({ selection: [], selectedFamily: null });
      return;
    }
    if (mode === "toggle") {
      const next = selection.includes(family)
        ? selection.filter((f) => f !== family)
        : [...selection, family];
      set({ selection: next, selectedFamily: family });
      return;
    }
    if (mode === "range" && selectedFamily) {
      const a = order.indexOf(selectedFamily);
      const b = order.indexOf(family);
      if (a !== -1 && b !== -1) {
        const range = order.slice(Math.min(a, b), Math.max(a, b) + 1);
        set({ selection: [...new Set([...selection, ...range])], selectedFamily: family });
        return;
      }
    }
    set({ selection: [family], selectedFamily: family });
  },

  selectAll: () => {
    const order = get().visibleOrder;
    if (order.length === 0) return;
    const current = get().selectedFamily;
    set({
      selection: [...order],
      selectedFamily: current && order.includes(current) ? current : null,
    });
  },

  toggleSelected: (family, range = false) => {
    const { selection, selectedFamily, visibleOrder } = get();
    const anchor = selection[selection.length - 1];
    if (range && anchor && anchor !== family) {
      const a = visibleOrder.indexOf(anchor);
      const b = visibleOrder.indexOf(family);
      if (a !== -1 && b !== -1) {
        const span = visibleOrder.slice(Math.min(a, b), Math.max(a, b) + 1);
        const rest = span.filter((f) => !selection.includes(f) && f !== family);
        set({ selection: [...selection, ...rest, family] });
        return;
      }
    }
    if (selection.includes(family)) {
      set({
        selection: selection.filter((f) => f !== family),
        selectedFamily: selectedFamily === family ? null : selectedFamily,
      });
      return;
    }
    set({ selection: [...selection, family] });
  },

  openCompare: (families) => set({ compare: families.slice(0, 4), comparePicking: false }),
  closeCompare: () => set({ compare: null }),
  setComparePicking: (comparePicking) => set({ comparePicking }),

  togglePick: (family) =>
    set((s) => ({
      selection: s.selection.includes(family)
        ? s.selection.filter((f) => f !== family)
        : [...s.selection, family],
    })),
  setSettingsOpen: (settingsOpen, page) =>
    set(page ? { settingsOpen, settingsPage: page } : { settingsOpen }),
  setHelpOpen: (helpOpen) => set({ helpOpen }),
  setPaletteOpen: (paletteOpen) => set({ paletteOpen }),

  loadEditors: async () => {
    try {
      const info = await ipc.editorsGet();
      set({ editors: info.editors, editorSuggestion: info.suggested });
    } catch {
    }
  },

  addEditor: async () => {
    try {
      const editors = await ipc.editorAdd(t("settings.editorPickTitle"));
      if (editors) set({ editors });
    } catch (e) {
      toast.error(t("toast.couldntAddEditor"), String(e));
    }
    await get().loadEditors();
  },

  addSuggestedEditor: async () => {
    try {
      set({ editors: await ipc.editorAddDetected(), editorSuggestion: null });
    } catch (e) {
      toast.error(t("toast.couldntAddEditor"), String(e));
    }
  },

  updateEditor: async (id, name, args) => {
    try {
      set({ editors: await ipc.editorUpdate(id, name, args) });
    } catch (e) {
      toast.error(t("toast.couldntSaveSettings"), String(e));
    }
  },

  removeEditor: async (id) => {
    try {
      set({ editors: await ipc.editorRemove(id) });
    } catch (e) {
      toast.error(t("toast.couldntSaveSettings"), String(e));
    }
    await get().loadEditors();
  },

  openInEditor: async (editor, family) => {
    const path = editorPath(family.faces);
    if (!path) return;
    try {
      await ipc.editorOpen(editor.id, path);
    } catch (e) {
      toast.error(t("toast.couldntOpenInEditor", { name: editor.name }), String(e));
    }
  },

  updateSettings: async (settings) => {
    const prev = get().settings;
    set({ settings });
    try {
      await ipc.setSettings(settings);
    } catch (e) {
      set({ settings: prev });
      toast.error(t("toast.couldntSaveSettings"), String(e));
      return;
    }

    const dirsChanged =
      prev.extraDirs.length !== settings.extraDirs.length ||
      prev.extraDirs.some((d, i) => d !== settings.extraDirs[i]) ||
      prev.libraryDir !== settings.libraryDir ||
      prev.libraryDirEnabled !== settings.libraryDirEnabled;
    if (!dirsChanged) return;
    const before = get().fonts.length;
    const firstScan = before === 0 && get().phase === "scanning";
    if (!(await get().rescan()) || firstScan) return;
    const after = get().fonts.length;
    const added = settings.extraDirs.length > prev.extraDirs.length;
    toast.success(
      t("toast.libraryUpdated"),
      after > before
        ? t("toast.newFontsFound", { count: after - before })
        : after < before
          ? t("toast.fontsRemoved", { count: before - after })
          : added
            ? t("toast.noFontsInFolder")
            : t("toast.libraryUnchanged"),
    );
  },

  pollAffinityLink: async () => {
    try {
      const link = await ipc.affinityLink();
      if (link) set({ affinityConnection: link });
    } catch {
      return;
    }
  },
  refreshAffinityConnection: async () => {
    try {
      set({ affinityConnection: await ipc.affinityConnection() });
    } catch {
      set({
        affinityConnection: { reachable: false, version: null, docCount: 0, error: null },
      });
    }
  },

  loadOnlineCatalogue: async (force) => {
    if (!get().settings.onlineFontsEnabled) return;
    if (get().onlineLoading) return;
    set({ onlineLoading: true, onlineError: null });
    try {
      const cat = await ipc.onlineCatalogue(force);
      set({ onlineFamilies: cat.families, onlineFetchedAt: cat.fetchedAt, onlineLoading: false });
    } catch (e) {
      set({ onlineLoading: false, onlineError: String(e) });
    }
  },

  setOnlineQuery: (onlineQuery) => set({ onlineQuery }),
  setOnlineCategory: (onlineCategory) => set({ onlineCategory }),
  setOnlineLicense: (onlineLicense) => set({ onlineLicense }),
  setOnlineVariableOnly: (onlineVariableOnly) => set({ onlineVariableOnly }),

  openOnlineFamily: async (id) => {
    set({ onlineDetailLoading: true, onlineDetail: null, onlinePreviewPath: null });
    try {
      const detail = await ipc.onlineFamily(id);
      set({ onlineDetail: detail, onlineDetailLoading: false });
    } catch (e) {
      set({ onlineDetailLoading: false });
      toast.error(t("toast.onlineDetailFailed"), String(e));
      return;
    }
    try {
      const path = await ipc.onlinePreview(id);
      if (get().onlineDetail?.id === id) set({ onlinePreviewPath: path });
    } catch {
      set({ onlinePreviewPath: null });
    }
  },

  closeOnlineFamily: () => {
    const { onlineDetail, onlineDownloading } = get();
    if (onlineDetail && onlineDownloading !== onlineDetail.id) {
      void ipc.onlineClearStaging(onlineDetail.id);
    }
    set({ onlineDetail: null, onlinePreviewPath: null });
  },

  installOnlineFamily: async (id) => {
    if (get().onlineDownloading) return;
    set({ onlineDownloading: id, onlineProgress: null });
    try {
      const res = await ipc.onlineDownload(id);
      await get().installPaths(res.paths, "move");
      const existing = get().tags[res.family] ?? [];
      if (!existing.includes("Online")) {
        await get().setFamilyTags(res.family, [...existing, "Online"]);
      }
      await ipc.onlineClearStaging(id);
      set({ onlineDetail: null, onlinePreviewPath: null });
    } catch (e) {
      toast.error(t("toast.onlineDownloadFailed"), String(e));
    } finally {
      set({ onlineDownloading: null, onlineProgress: null });
    }
  },

  setOnlineSource: (onlineSource) => set({ onlineSource }),

  loadNerdCatalogue: async (force) => {
    if (!get().settings.onlineFontsEnabled) return;
    if (get().nerdLoading) return;
    set({ nerdLoading: true, nerdError: null });
    try {
      const cat = await ipc.nerdCatalogue(force);
      set({ nerdFamilies: cat.families, nerdFetchedAt: cat.fetchedAt, nerdRelease: cat.release, nerdLoading: false });
    } catch (e) {
      set({ nerdLoading: false, nerdError: String(e) });
    }
  },

  openNerdFamily: async (id) => {
    const fam = get().nerdFamilies?.find((f) => f.id === id) ?? null;
    set({ nerdDetail: fam, nerdPreviewPath: null });
    if (!fam) return;
    try {
      const path = await ipc.nerdPreview(id);
      if (get().nerdDetail?.id === id) set({ nerdPreviewPath: path });
    } catch {
      set({ nerdPreviewPath: null });
    }
  },

  closeNerdFamily: () => {
    const { nerdDetail, onlineDownloading } = get();
    if (nerdDetail && onlineDownloading !== `nerd:${nerdDetail.id}`) {
      void ipc.nerdClearStaging(nerdDetail.id);
    }
    set({ nerdDetail: null, nerdPreviewPath: null });
  },

  installNerdFamily: async (id, variants) => {
    if (get().onlineDownloading || variants.length === 0) return;
    set({ onlineDownloading: `nerd:${id}`, onlineProgress: null });
    try {
      const res = await ipc.nerdDownload(id, variants);
      await get().installPaths(res.paths, "move");
      for (const family of res.families) {
        const existing = get().tags[family] ?? [];
        if (!existing.includes("Online")) await get().setFamilyTags(family, [...existing, "Online"]);
      }
      await ipc.nerdClearStaging(id);
      set({ nerdDetail: null, nerdPreviewPath: null });
    } catch (e) {
      toast.error(t("toast.onlineDownloadFailed"), String(e));
    } finally {
      set({ onlineDownloading: null, onlineProgress: null });
    }
  },

  setMotionPref: (motionPref) => {
    set({ motionPref });
    applyMotionPref(motionPref);
    persistPrefs(get);
  },

  setSoundPref: (soundPref) => {
    set({ soundPref });
    setSoundLevel(soundPref);
    persistPrefs(get);
  },

  setThemePref: (themePref) => {
    set({ themePref });
    applyTheme(themePref, true);
    persistPrefs(get);
  },

  setLocalePref: (localePref) => {
    set({ localePref });
    applyLocalePref(localePref);
    persistPrefs(get);
  },

  setBulkTagFor: (bulkTagFor) => set({ bulkTagFor }),

  startTour: () => set({ tourStep: 0 }),
  setTourStep: (tourStep) => set({ tourStep }),
  endTour: () => {
    set({ tourStep: null, onboarded: true, selectedFamily: null, selection: [] });
    persistPrefs(get);
  },

  applyTagToFamilies: async (tag, families) => {
    const clean = tag.trim().toLowerCase();
    if (!clean || families.length === 0) return;
    const prev = get().tags;
    const removing = families.every((f) => (prev[f] ?? []).includes(clean));
    const next = { ...prev };
    const changed: string[] = [];
    for (const family of families) {
      const current = prev[family] ?? [];
      if (removing) {
        const kept = current.filter((x) => x !== clean);
        if (kept.length > 0) next[family] = kept;
        else delete next[family];
        changed.push(family);
      } else if (!current.includes(clean)) {
        next[family] = [...current, clean];
        changed.push(family);
      }
    }
    if (changed.length === 0) return;
    set({ tags: next });
    try {
      for (const family of changed) await ipc.setTags(family, next[family] ?? []);
    } catch (e) {
      set({ tags: prev });
      toast.error(t("toast.couldntSaveTags"), String(e));
    }
  },

  setDuplicateReport: (duplicateReport) => set({ duplicateReport }),

  setPanelWidth: (panelWidth) => {
    set({ panelWidth: Math.min(560, Math.max(300, panelWidth)) });
    persistPrefs(get);
  },

  setAppearance: (appearance, animate = false) => {
    set({ appearance });
    applyAppearance(appearance, animate);
    persistPrefs(get);
  },

  setSidebarWidth: (w) => {
    set({ sidebarWidth: clampSidebarWidth(w) });
    persistPrefs(get);
  },

  setSidebarOrder: (order) => {
    set({ sidebarOrder: normalizeOrder(order, BROWSE_IDS) });
    persistPrefs(get);
  },

  setSectionOrder: (order) => {
    set({ sectionOrder: normalizeOrder(order, SECTION_IDS) });
    persistPrefs(get);
  },

  setSidebarHidden: (id, hidden) => {
    const cur = get().sidebarHidden.filter((x) => x !== id);
    set({ sidebarHidden: hidden ? [...cur, id] : cur });
    persistPrefs(get);
  },

  resetSidebar: () => {
    set({
      sidebarWidth: SIDEBAR_DEFAULT_WIDTH,
      sidebarOrder: [...BROWSE_IDS],
      sectionOrder: [...SECTION_IDS],
      sidebarHidden: [],
    });
    persistPrefs(get);
  },

  setSampleText: (sampleText) => {
    set({ sampleText });
    persistPrefs(get);
  },
  setSizeIndex: (sizeIndex) => {
    set({ sizeIndex });
    persistPrefs(get);
  },
  setViewMode: (viewMode) => {
    set({ viewMode });
    persistPrefs(get);
  },

  setExpandStyles: (expandStyles) => {
    set({ expandStyles });
    persistPrefs(get);
  },
  setGlyphSize: (px) => {
    set({ glyphSize: clampGlyphSize(px) });
    persistPrefs(get);
  },
  setPreviewUppercase: (previewUppercase) => {
    set({ previewUppercase });
    persistPrefs(get);
  },
  setPreviewFile: (path, rivals) => {
    const previewFiles = pickPreviewFile(get().previewFiles, path, rivals);
    set({ previewFiles, fonts: markPreferred(get().fonts, previewFiles) });
    persistPrefs(get);
  },
  setSort: (sort) => {
    set({ sort });
    persistPrefs(get);
  },
  setSearch: (search) => set({ search }),
  toggleClassFilter: (c) => {
    const cur = get().classFilter;
    set({ classFilter: cur.includes(c) ? cur.filter((x) => x !== c) : [...cur, c] });
  },
  toggleScriptFilter: (s) => {
    const cur = get().scriptFilter;
    set({ scriptFilter: cur.includes(s) ? cur.filter((x) => x !== s) : [...cur, s] });
  },
  setVariableOnly: (variableOnly) => set({ variableOnly }),
  toggleFormat: (f) => {
    const cur = get().formatFilter;
    set({ formatFilter: cur.includes(f) ? cur.filter((x) => x !== f) : [...cur, f] });
  },
  toggleFeature: (tag) => {
    const cur = get().featureFilter;
    set({ featureFilter: cur.includes(tag) ? cur.filter((x) => x !== tag) : [...cur, tag] });
  },
  setSourceFilter: (v) => {
    set({ sourceFilter: v });
  },
  setCharFilter: (ch) => {
    const first = [...ch.trim()][0] ?? "";
    if (!first) {
      set({ charFilter: "", charMatches: null, charSearching: false });
      return;
    }
    const cp = first.codePointAt(0);
    if (cp === undefined) return;
    set({ charFilter: first, charSearching: true });
    const paths = [...new Set(get().fonts.map((f) => f.path))];
    void ipc
      .fontsWithChar(paths, cp)
      .then((hits) => {
        if (get().charFilter !== first) return;
        const hitSet = new Set(hits);
        const families = new Set(
          get().fonts.filter((f) => hitSet.has(f.path)).map((f) => f.family),
        );
        set({ charMatches: [...families], charSearching: false });
      })
      .catch((e) => {
        if (get().charFilter !== first) return;
        set({ charMatches: [], charSearching: false });
        toast.error(t("toast.charSearchFailed"), String(e));
      });
  },
  toggleSection: (id) => {
    const cur = get().collapsedSections;
    set({ collapsedSections: cur.includes(id) ? cur.filter((x) => x !== id) : [...cur, id] });
    persistPrefs(get);
  },
  setTransparencyPref: (transparencyPref) => {
    set({ transparencyPref });
    applyTransparencyPref(transparencyPref);
    persistPrefs(get);
  },
  setCloseToTray: (closeToTray) => {
    set({ closeToTray });
    persistPrefs(get);
  },
  setStartMinimized: (startMinimized) => {
    set({ startMinimized });
    persistPrefs(get);
  },
  setUiScale: (uiScale) => {
    set({ uiScale });
    persistPrefs(get);
    void ipc
      .setUiScale(uiScale === "auto" ? null : uiScale)
      .then((applied) => set({ appliedScale: applied }))
      .catch(() => {
      });
  },
  setToggleableOnly: (toggleableOnly) => set({ toggleableOnly }),

  clearFilters: () => {
    set({
      classFilter: [],
      scriptFilter: [],
      formatFilter: [],
      featureFilter: [],
      sourceFilter: "all",
      variableOnly: false,
      toggleableOnly: false,
    });
    get().setCharFilter("");
  },

  exportLibraryData: async (dest) => {
    const { tags, collections, favorites, notes } = get();
    const payload = {
      app: "ZFontManager",
      version: 1,
      exportedAt: new Date().toISOString(),
      tags,
      collections,
      favorites,
      notes,
    };
    try {
      await ipc.writeTextFile(dest, JSON.stringify(payload, null, 2));
      toast.success(t("toast.libraryDataExported"), dest, "install");
    } catch (e) {
      toast.error(t("toast.exportFailed"), String(e));
    }
  },

  importLibraryData: async (src) => {
    try {
      const raw: unknown = JSON.parse(await ipc.readTextFile(src));
      const d = raw as Partial<{
        app: string;
        tags: Record<string, string[]>;
        collections: Record<string, string[]>;
        favorites: string[];
        notes: Record<string, string>;
      }>;
      if (d?.app !== "ZFontManager") {
        toast.error(t("toast.notAnExport"), t("toast.notAnExportSub"));
        return;
      }
      let touched = 0;
      const state = get();
      if (d.tags) {
        for (const [family, list] of Object.entries(d.tags)) {
          if (!Array.isArray(list)) continue;
          const existing = state.tags[family] ?? [];
          const merged = [...new Set([...existing, ...list.map(String)])];
          if (merged.length === existing.length) continue;
          await get().setFamilyTags(family, merged);
          touched++;
        }
      }
      if (d.collections) {
        for (const [name, members] of Object.entries(d.collections)) {
          if (!Array.isArray(members)) continue;
          const existing = get().collections[name];
          const merged = [...new Set([...(existing ?? []), ...members.map(String)])];
          if (existing && merged.length === existing.length) continue;
          set({ collections: { ...get().collections, [name]: merged } });
          await ipc.setCollection(name, merged);
          touched++;
        }
      }
      if (Array.isArray(d.favorites)) {
        for (const family of d.favorites.map(String)) {
          if (!get().favorites.includes(family)) {
            set({ favorites: [...get().favorites, family] });
            await ipc.setFavorite(family, true);
            touched++;
          }
        }
      }
      if (d.notes) {
        for (const [family, note] of Object.entries(d.notes)) {
          if (typeof note !== "string" || get().notes[family]) continue;
          await get().setFamilyNote(family, note);
          touched++;
        }
      }
      toast.success(
        t("toast.libraryDataImported"),
        t("toast.entriesMerged", { count: touched }),
        "restore",
      );
    } catch (e) {
      toast.error(t("toast.importFailed"), String(e));
    }
  },
  setNav: (nav) => set({ nav, selectedFamily: null, selection: [] }),
  select: (selectedFamily) =>
    set({ selectedFamily, selection: selectedFamily ? [selectedFamily] : [] }),
}));

const styleOrder = (f: FontFace) => f.weight * 2 + (f.italic ? 1 : 0);

export function computeFamilies(
  fonts: FontFace[],
  tags: Record<string, string[]>,
): Map<string, Family> {
  const map = new Map<string, Family>();
  for (const f of fonts) {
    let fam = map.get(f.family);
    if (!fam) {
      fam = {
        name: f.family,
        faces: [],
        styleCount: 0,
        webOnly: false,
        formats: [],
        isVariable: false,
        active: false,
        partial: false,
        activeCount: 0,
        deactivatable: false,
        tags: tags[f.family] ?? [],
        totalSize: 0,
        installedAt: null,
        foundry: null,
        classification: "unknown",
        scripts: [],
        features: [],
        glyphCount: 0,
      };
      map.set(f.family, fam);
    }
    fam.faces.push(f);
    if (!fam.formats.includes(f.format)) fam.formats.push(f.format);
    fam.isVariable ||= f.isVariable;
    fam.foundry ??= f.foundry;

    if (fam.classification === "unknown") fam.classification = f.classification;
    for (const s of f.scripts ?? []) {
      if (!fam.scripts.includes(s)) fam.scripts.push(s);
    }
    for (const ft of f.features ?? []) {
      if (!fam.features.includes(ft)) fam.features.push(ft);
    }
    fam.glyphCount = Math.max(fam.glyphCount, f.glyphCount ?? 0);
    fam.deactivatable ||= f.deactivatable;
    fam.totalSize += f.fileSize;
    if (f.createdAt != null && (fam.installedAt == null || f.createdAt > fam.installedAt)) {
      fam.installedAt = f.createdAt;
    }
  }
  for (const fam of map.values()) {
    fam.faces.sort((a, b) => styleOrder(a) - styleOrder(b));
    fam.formats = sortFormats(fam.formats);
    fam.styleCount = styleGroups(fam.faces).length;
    fam.webOnly = fam.faces.every((f) => f.installable === false);
    Object.assign(fam, familyActivation(fam.faces));
  }
  return map;
}

export function selectVisibleFamilies(s: {
  fonts: FontFace[];
  tags: Record<string, string[]>;
  collections: Record<string, string[]>;
  favorites: string[];
  sessionActivated: string[];
  lastImported: string[];
  notes: Record<string, string>;
  search: string;
  classFilter: Classification[];
  scriptFilter: string[];
  formatFilter: FontFormat[];
  featureFilter: string[];
  sourceFilter: SourceFilter;
  charFilter: string;
  charMatches: string[] | null;
  variableOnly: boolean;
  toggleableOnly: boolean;
  nav: Nav;
  sort: SortMode;
}): Family[] {
  const families = [...familiesFor(s.fonts, s.tags).values()];
  const q = s.search.trim().toLowerCase();
  let out = families;
  if (s.classFilter.length > 0) {
    out = out.filter((f) => s.classFilter.includes(f.classification));
  }
  if (s.scriptFilter.length > 0) {
    out = out.filter((f) => s.scriptFilter.every((sc) => f.scripts.includes(sc)));
  }
  if (s.formatFilter.length > 0) {
    out = out.filter((f) => f.formats.some((fmt) => s.formatFilter.includes(fmt as FontFormat)));
  }
  if (s.featureFilter.length > 0) {
    out = out.filter((f) => s.featureFilter.every((tag) => f.features.includes(tag)));
  }
  if (s.sourceFilter === "system") {
    out = out.filter((f) => f.faces.length > 0 && f.faces.every((fc) => fc.source === "system"));
  }
  if (s.sourceFilter === "user") {
    out = out.filter((f) => f.faces.some((fc) => fc.source !== "system"));
  }
  if (s.charFilter) {
    const hits = s.charMatches;
    out = hits === null ? [] : out.filter((f) => hits.includes(f.name));
  }
  if (s.variableOnly) {
    out = out.filter((f) => f.isVariable);
  }
  if (s.toggleableOnly) {
    out = out.filter((f) => f.deactivatable);
  }
  if (s.nav.kind === "tag") {
    const tag = s.nav.tag;
    out = out.filter((f) => f.tags.includes(tag));
  }
  if (s.nav.kind === "collection") {
    const members = s.collections[s.nav.name] ?? [];
    out = out.filter((f) => members.includes(f.name));
  }
  if (s.nav.kind === "favorites") {
    out = out.filter((f) => s.favorites.includes(f.name));
  }
  if (s.nav.kind === "lastImported") {
    out = out.filter((f) => s.lastImported.includes(f.name));
  }
  if (s.nav.kind === "activated") {
    out = out.filter((f) => (f.active || f.partial) && !s.sessionActivated.includes(f.name));
  }
  if (s.nav.kind === "activatedSession") {
    out = out.filter((f) => s.sessionActivated.includes(f.name));
  }
  if (s.nav.kind === "deactivated") {
    out = out.filter((f) => !f.active && !f.webOnly);
  }
  if (s.nav.kind === "folder") {
    const dir = s.nav.path;
    out = out.filter((f) => f.faces.some((face) => inFolder(face.path, dir)));
  }
  if (s.nav.kind === "system") {
    out = out.filter((f) => f.faces.length > 0 && f.faces.every((face) => face.source === "system"));
  }
  if (q) {
    out = out.filter(
      (f) =>
        f.name.toLowerCase().includes(q) ||
        f.tags.some((t) => t.toLowerCase().includes(q)) ||
        f.formats.some((fmt) => fmt.includes(q)) ||
        (f.foundry?.toLowerCase().includes(q) ?? false) ||
        (s.notes[f.name]?.toLowerCase().includes(q) ?? false),
    );
  }
  switch (s.sort) {
    case "newest":
    case "oldest":
      out.sort(byInstallDate(s.sort));
      break;
    case "styles":
      out.sort((a, b) => b.styleCount - a.styleCount || a.name.localeCompare(b.name));
      break;
    case "size":
      out.sort((a, b) => b.totalSize - a.totalSize || a.name.localeCompare(b.name));
      break;
    case "glyphs":
      out.sort((a, b) => b.glyphCount - a.glyphCount || a.name.localeCompare(b.name));
      break;
    default:
      out.sort((a, b) => a.name.localeCompare(b.name));
  }
  return out;
}

export function allTags(tags: Record<string, string[]>): Map<string, number> {
  const m = new Map<string, number>();
  for (const list of Object.values(tags)) {
    for (const t of list) m.set(t, (m.get(t) ?? 0) + 1);
  }
  return new Map([...m.entries()].sort((a, b) => a[0].localeCompare(b[0])));
}

const familyCache = new WeakMap<FontFace[], WeakMap<object, Map<string, Family>>>();

export function familiesFor(
  fonts: FontFace[],
  tags: Record<string, string[]>,
): Map<string, Family> {
  let byTags = familyCache.get(fonts);
  if (!byTags) {
    byTags = new WeakMap();
    familyCache.set(fonts, byTags);
  }
  let result = byTags.get(tags);
  if (!result) {
    result = computeFamilies(fonts, tags);
    byTags.set(tags, result);
  }
  return result;
}

const sameNamesCache = new WeakMap<FontFace[], SameNames>();

const activeConflictCache = new WeakMap<FontFace[], Map<string, FontConflict[]>>();

function shortList(names: string[]): string {
  return names.length > 6 ? `${names.slice(0, 6).join(", ")}, …` : names.join(", ");
}

export function activeConflictsFor(fonts: FontFace[]): Map<string, FontConflict[]> {
  let cached = activeConflictCache.get(fonts);
  if (!cached) {
    cached = sameNames(fonts.filter((f) => f.active)).conflicts;
    activeConflictCache.set(fonts, cached);
  }
  return cached;
}

function sameNamesFor(fonts: FontFace[]): SameNames {
  let cached = sameNamesCache.get(fonts);
  if (!cached) {
    cached = sameNames(fonts);
    sameNamesCache.set(fonts, cached);
  }
  return cached;
}

export function conflictsFor(fonts: FontFace[]): Map<string, FontConflict[]> {
  return sameNamesFor(fonts).conflicts;
}

export function aliasesFor(fonts: FontFace[]): Map<string, FontConflict[]> {
  return sameNamesFor(fonts).aliases;
}
