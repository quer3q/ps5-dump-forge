// Build's Apply update step: a picked PS4 update .pkg merged into the PS4 game .pkg source (core `patch_base`).

import { useRef } from "react";

import { api, errorText, pick, type Inspection } from "../api";
import { dirname, isNetwork } from "../common";
import { gameTitle, msg, useMessages } from "../i18n";
import { Icon } from "../icons";
import { defineStep, type BuildCtx } from "./steps";

interface State {
  update: string | null;
  info: Inspection | null;
  error: string | null;
}

const none: State = { update: null, info: null, error: null };

function Body({ ctx, state, set }: { ctx: BuildCtx; state: State; set: (p: Partial<State>) => void }) {
  const m = useMessages();
  const t = m.build;
  const picked = useRef<string | null>(null);
  const choose = async () => {
    const path = await pick({ directory: false, title: t.ps4UpdatePickTitle, extensions: ["pkg"], start: dirname(state.update ?? ctx.source!) });
    if (path === null) return;
    picked.current = path;
    set({ update: path, info: null, error: null });
    try {
      const got = await api.inspect(path);
      if (picked.current === path) set({ info: got });
    } catch (e) {
      // An older pick's late answer: dropped.
      if (picked.current === path) set({ error: errorText(e) });
    }
  };
  const i = state.info;
  return (
    <div className="field">
      <div className="row">
        <span className="out-box path grow">{state.update ?? <span className="muted">{t.ps4UpdateNone}</span>}</span>
        <button type="button" className="small" onClick={() => void choose()}>
          <Icon name="folder" />
          {state.update ? m.wbPatch.changeBase : m.common.pickButton}
        </button>
        {state.update && (
          <button type="button" className="small danger" onClick={() => set(none)}>
            {t.wbRemove}
          </button>
        )}
      </div>
      {i && <p className="muted">{t.ps4UpdateLine(gameTitle(i.title_names, i.title_name) ?? i.title_id ?? "", i.version ?? "")}</p>}
    </div>
  );
}

export const ps4UpdateStep = defineStep<State>({
  id: "ps4update",
  title: () => msg().build.ps4UpdateTitle,
  initial: none,
  available: (c) => c.ins?.ps4_kind === "game" && c.ins.kind === "pkg" && !!c.source && !isNetwork(c.source),
  onSource: () => none,
  Body,
  // shortcut: the generated output name keeps the game's version, not the update's; rename by hand.
  request: (c, s, req) => (s.update ? { ...req, source: s.update, patch_base: c.source } : req),
  summary: (_c, s) => (s.update && s.info ? [{ text: msg().build.ps4UpdateSummary(s.info.version ?? "") }] : []),
  findings(c, s) {
    const m = msg();
    if (!s.update) return [];
    if (isNetwork(s.update)) return [m.wbPatch.onDevice];
    if (s.error) return [s.error];
    if (!s.info) return [m.wbCheck.running];
    if (s.info.ps4_kind !== "patch") return [m.build.ps4UpdateNotUpdate];
    if (s.info.title_id !== c.ins!.title_id) return [m.wbPatch.otherGame(s.info.title_id ?? "", c.ins!.title_id ?? "")];
    return [];
  },
});
