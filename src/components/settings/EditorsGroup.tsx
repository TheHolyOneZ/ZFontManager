import { FilePen, Plus, X } from "lucide-react";
import { useEffect, useState, type KeyboardEvent } from "react";
import type { Editor } from "../../lib/ipc";
import { useT } from "../../lib/i18n";
import { useFontStore } from "../../state/fontStore";
import { Group, Row } from "./kit";

const MARK = "\u0001";

function EditorRow({ editor }: { editor: Editor }) {
  const t = useT();
  const updateEditor = useFontStore((s) => s.updateEditor);
  const removeEditor = useFontStore((s) => s.removeEditor);
  const [name, setName] = useState(editor.name);
  const [args, setArgs] = useState(editor.args);

  useEffect(() => setName(editor.name), [editor.name]);
  useEffect(() => setArgs(editor.args), [editor.args]);

  const commit = () => {
    const nextName = name.trim() || editor.name;
    const nextArgs = args.trim();
    setName(nextName);
    setArgs(nextArgs);
    if (nextName !== editor.name || nextArgs !== editor.args) {
      void updateEditor(editor.id, nextName, nextArgs);
    }
  };

  const onKeyDown = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter") e.currentTarget.blur();
    if (e.key === "Escape" && (name !== editor.name || args !== editor.args)) {
      e.stopPropagation();
      e.nativeEvent.stopImmediatePropagation();
      setName(editor.name);
      setArgs(editor.args);
    }
  };

  return (
    <div className="set-editor" data-editor={editor.id}>
      <FilePen size={13} strokeWidth={1.5} className="set-editor-icon" aria-hidden />
      <div className="set-editor-fields">
        <div className="set-editor-line">
          <input
            className="set-editor-input set-editor-name"
            value={name}
            onChange={(e) => setName(e.target.value)}
            onBlur={commit}
            onKeyDown={onKeyDown}
            aria-label={t("settings.editorName")}
            spellCheck={false}
          />
          <input
            className="set-editor-input set-editor-args"
            value={args}
            onChange={(e) => setArgs(e.target.value)}
            onBlur={commit}
            onKeyDown={onKeyDown}
            placeholder={t("settings.editorArgs")}
            aria-label={t("settings.editorArgs")}
            spellCheck={false}
          />
        </div>
        <span className="set-editor-program" title={editor.program}>
          {editor.program}
        </span>
      </div>
      <button
        className="set-icon-btn set-editor-remove"
        aria-label={t("settings.removeEditor", { name: editor.name })}
        title={t("settings.removeEditor", { name: editor.name })}
        onClick={() => void removeEditor(editor.id)}
      >
        <X size={12} strokeWidth={1.6} />
      </button>
    </div>
  );
}

export function EditorsGroup() {
  const t = useT();
  const openState = useFontStore((s) => s.settingsOpen);
  const editors = useFontStore((s) => s.editors);
  const suggestion = useFontStore((s) => s.editorSuggestion);
  const loadEditors = useFontStore((s) => s.loadEditors);
  const addEditor = useFontStore((s) => s.addEditor);
  const addSuggestedEditor = useFontStore((s) => s.addSuggestedEditor);
  const [picking, setPicking] = useState(false);

  useEffect(() => {
    if (openState) void loadEditors();
  }, [openState, loadEditors]);

  const pick = async () => {
    setPicking(true);
    try {
      await addEditor();
    } finally {
      setPicking(false);
    }
  };

  const [before, after = ""] = t("settings.editorsHelp", { file: MARK }).split(MARK);

  return (
    <Group title={t("settings.editors")}>
      <Row
        label={t("settings.editors")}
        sub={t("settings.editorsSub")}
        keywords="fontforge open with program external edit glyph"
        stack
      >
        <div className="set-folders">
          {editors.length === 0 && <p className="set-editor-empty">{t("settings.editorsEmpty")}</p>}
          {editors.map((editor) => (
            <EditorRow key={editor.id} editor={editor} />
          ))}
          <div className="set-actions set-actions-inline">
            <button className="set-btn" onClick={() => void pick()} disabled={picking}>
              <Plus size={13} strokeWidth={1.5} />
              {t("settings.addEditor")}
            </button>
            {suggestion && (
              <button
                className="set-btn"
                title={suggestion.program}
                onClick={() => void addSuggestedEditor()}
              >
                <FilePen size={13} strokeWidth={1.5} />
                {t("settings.addFoundEditor", { name: suggestion.name })}
              </button>
            )}
          </div>
        </div>
      </Row>
      <p className="set-note">
        {before}
        <code className="set-code">{"{file}"}</code>
        {after}
      </p>
    </Group>
  );
}
