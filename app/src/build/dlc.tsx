// Build's DLC step: with an fpkg target, one more fpkg per DLC the game's dlc_emu.ini lists.

import type { Dlc } from "../api";
import { pick } from "../api";
import { PathLine } from "../common";
import { msg, useMessages } from "../i18n";
import { Icon } from "../icons";
import { Toggle } from "./fields";
import { defineStep, type BuildCtx, type DeriveCtx } from "./steps";

export interface DlcState {
  on: boolean;
  /** null: the game's output folder. */
  dir: string | null;
}

/** The DLC core can package: a [PSAC] or [PSAL] entry of dlc_emu.ini. */
const buildable = (c: DeriveCtx): Dlc[] => (c.ins?.dlcs ?? []).filter((d) => d.section !== null);

const folder = (c: BuildCtx, s: DlcState) => s.dir ?? c.out.dir;

export const dlcStep = defineStep<DlcState>({
  id: "dlc",
  title: () => msg().build.dlcTitle,
  initial: { on: false, dir: null },
  available: (c) => c.format === "pkg" && !c.ins?.patch && buildable(c).length > 0,
  onSource: (_c, s) => ({ ...s, dir: null }),
  Body({ ctx, state, set }) {
    const t = useMessages().build;
    const c = useMessages().common;
    const n = buildable(ctx).length;
    const choose = async () => {
      const dir = await pick({ directory: true, title: t.dlcPick, start: folder(ctx, state) || undefined, devices: true });
      if (dir !== null) set({ dir });
    };
    return (
      <>
        <Toggle label={t.dlcSwitch(n)} checked={state.on} onChange={(on) => set({ on })} tip={t.dlcHint} />
        {state.on && (
          <div className="field inner">
            <span className="label">{state.dir === null ? t.dlcSameFolder : t.dlcFolder}</span>
            {state.dir !== null && <PathLine path={state.dir} />}
            <div className="row">
              <button type="button" className="small" onClick={() => void choose()}>
                <Icon name="folder" />
                {c.pickButton}
              </button>
              {state.dir !== null && (
                <button type="button" className="small" onClick={() => set({ dir: null })}>
                  {t.dlcSameFolder}
                </button>
              )}
            </div>
          </div>
        )}
      </>
    );
  },
  request: (_c, _s, req) => req,
  summary: (c, s) => (s.on ? [{ text: msg().build.dlcSummary(buildable(c).length), tone: "muted" as const }] : []),
  // One job for every DLC (the server queues at most 8), queued before the game's: the game's request minus options a DLC's package refuses.
  extraJobs: (c, s, req) =>
    s.on
      ? [
          {
            ...req,
            output: folder(c, s),
            dlc: buildable(c).map((d) => d.content_id),
            remove_backport: false,
            delete_source: false,
            restore_metadata: false,
            lz4: null,
            zstd_pack: false,
            zstd_unpack: false,
            pack_profile: null,
          },
        ]
      : [],
});
