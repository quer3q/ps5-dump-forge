// Build's From Workbench step: the language files Languages' "Use in Build" sent, left out of this build only.

import { msg, useMessages } from "../i18n";
import { Icon } from "../icons";
import { setHandoff } from "../workbench/store";
import { size } from "./formats";
import { defineStep } from "./steps";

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
  request: (c, _s, req) => ({ ...req, leave_out: c.handoff!.leaveOut }),
  summary: (c) => [{ text: msg().build.wbSummary(c.handoff!.languages.length, size(c.handoff!.bytes), c.handoff!.languages.join(", ")) }],
});
