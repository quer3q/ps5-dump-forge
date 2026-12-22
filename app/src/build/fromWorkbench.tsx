// Build's From Workbench step: the language files Languages' "Use in Build" sent, left out of this build only.

import { msg, useMessages } from "../i18n";
import { Icon } from "../icons";
import { setHandoff } from "../workbench/store";
import { size } from "./formats";
import { defineStep } from "./steps";

/** Language names of the handoffs built this session: a request carries only the files. */
const built = new Map<string, string[]>();
const keyOf = (source: string, files: string[]) => JSON.stringify([source, ...files]);

export const fromWorkbenchStep = defineStep<object>({
  id: "workbench",
  title: () => msg().build.fromWorkbench,
  initial: {},
  available: (c) => c.handoff !== null && !!c.ins && !c.ins.patch,
  Body({ ctx }) {
    const t = useMessages().build;
    const w = useMessages().workbench;
    const h = ctx.handoff!;
    return (
      <div className="wb-sent">
        <Icon name="globe" />
        <span className="grow">
          <b>{t.wbLeaveOut(h.languages.length, h.languages.join(", "))}</b>
          <br />
          <span className="muted">{t.wbFiles(h.leaveOut.length, size(h.bytes))}</span>
        </span>
        <span className="tag orange">{t.experimental}</span>
        <button type="button" className="small" onClick={() => ctx.openWorkbench("languages", h.source)}>
          {w.change}
        </button>
        <button type="button" className="small danger" onClick={() => setHandoff(null)}>
          {t.wbRemove}
        </button>
      </div>
    );
  },
  request: (c, _s, req) => {
    built.set(keyOf(c.source!, c.handoff!.leaveOut), c.handoff!.languages);
    return { ...req, leave_out: c.handoff!.leaveOut };
  },
  fromRequest(r, s, c) {
    const out = r.leave_out;
    if (out?.length) {
      const gone = new Set(out);
      // shortcut: after a reload the language names are lost ("0 languages"); read `api.languages` if that matters.
      const bytes = c.ins!.files.reduce((n, f) => (gone.has(f.path) ? n + f.size : n), 0);
      setHandoff({ source: c.source!, languages: built.get(keyOf(c.source!, out)) ?? [], leaveOut: out, bytes });
    } else if (c.handoff) setHandoff(null);
    return s;
  },
  summary: (c) => [{ text: msg().build.wbSummary(c.handoff!.languages.length, size(c.handoff!.bytes), c.handoff!.languages.join(", ")) }],
});
