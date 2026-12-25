// Build's whole-game switch: a PS4 folder or image marked as an update that is the game with it installed (core `whole_game`).

import type { Inspection } from "../api";
import { msg, useMessages } from "../i18n";
import { Toggle } from "./fields";
import { defineStep } from "./steps";

export const couldBeWhole = (ins: Inspection | null) => ins?.ps4_kind === "patch" && ins.kind !== "pkg";

// One object per source: effects keyed on `ins` don't rerun at each fold.
const folded = new WeakMap<Inspection, Inspection>();
export function asWholeGame(ins: Inspection): Inspection {
  const whole = folded.get(ins) ?? { ...ins, patch: false, ps4_kind: "game" as const };
  folded.set(ins, whole);
  return whole;
}

export const ps4WholeStep = defineStep<{ on: boolean }>({
  id: "ps4whole",
  title: () => msg().build.ps4WholeTitle,
  initial: { on: false },
  available: (c) => couldBeWhole(c.ins),
  context: (c, s) => (s.on ? { ins: asWholeGame(c.ins!) } : {}),
  onSource: () => ({ on: false }),
  fromRequest: (r) => ({ on: !!r.whole_game }),
  Body: function Body({ state, set }) {
    const t = useMessages().build;
    return (
      <>
        <Toggle label={t.ps4WholeSwitch} checked={state.on} onChange={(on) => set({ on })} />
        <p className="muted">{t.ps4WholeHint}</p>
      </>
    );
  },
  request: (_c, s, req) => (s.on ? { ...req, whole_game: true } : req),
  summary: () => [],
});
