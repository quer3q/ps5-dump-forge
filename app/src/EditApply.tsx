// The Edit tab's Apply: core's check of the changes, the mode, the confirmation, the edit request.
// A browser's files are uploaded on Apply: the check before it leaves them out.

import { useEffect, useRef, useState, type ReactNode } from "react";

import { KrakenLevelField } from "./build/fields";
import { api, errorText, prettyBytes, prettyDuration, type ConvertRequest, type RuntimePlatform, type KrakenLevel, type EditCheck, type Format, type Inspection } from "./api";
import type { SummaryLine } from "./build/steps";
import { getPrefs } from "./prefs";
import { Modal, openOverlay, usePlatform, useKrakenLevel } from "./common";
import type { AddSource, Pending } from "./EditChanges";
import { checkable, toEdits, type CoreEdit } from "./explorer";
import { useMessages } from "./i18n";
import type { Messages } from "./locales/en";
import { Icon } from "./icons";
import { GenerateSwitch, OutputField, type Output } from "./target";
import { joinPath } from "./paths";
import { readable } from "./peers";
import { ClosingCard } from "./workbench/parts";

export type Mode = "in_place" | "rebuild";

/** A browser's files: on the server only once uploaded (Apply). A path is read by core itself. */
export const uploaded = (src: AddSource) => !("path" in src);

/** The path core reads for an add from a host path (`rel`: a file inside that folder). */
export function hostPath(src: { path: string }, rel: string | null): string {
  return rel === null ? src.path : rel.split("/").reduce((dir, name) => joinPath(dir, name), src.path);
}

/** An edit job (`format` is ignored by core). `output`: the source (replaces it), or a new file for a rebuild. */
export function editRequest(source: string, kind: string, edits: CoreEdit[], rebuild: boolean, kraken?: KrakenLevel | null, output = source): ConvertRequest {
  return {
    source,
    format: kind as Format,
    output,
    compression_threads: null,
    inner: null,
    remove_backport: false,
    full_verify: false,
    edits,
    edit_rebuild: kind !== "folder" && rebuild,
    // A .pkg rebuild only; null: core's default for the device.
    ...(kind === "pkg" && rebuild && { kraken_level: kraken ?? getPrefs().krakenLevel }),
  };
}

/** Core's answer for `for` under `nonce`. `check` null with no error: only uploads (or `deferred` on them),
 * or `nothing` to change; `left`: uploads the check left out; `full`: Apply's own check with them in. */
export interface CheckState {
  for: readonly Pending[];
  nonce: number;
  check: EditCheck | null;
  error: string | null;
  left: number;
  deferred?: boolean;
  nothing?: boolean;
  full?: boolean;
}

/** Core's check, ~500 ms after the last change; the latest answer wins; a new `nonce` asks again. */
export function useEditCheck(
  source: string | null,
  ins: Inspection | null,
  changes: readonly Pending[],
  nonce: number,
  enabled: boolean,
  /** Keep the original: the rebuild's new file, so the numbers are its folder's. */
  keepOut: string | null = null,
) {
  const [state, setState] = useState<CheckState | null>(null);
  const seq = useRef(0);
  const held = useRef(state);
  held.current = state;
  useEffect(() => {
    // Apply's full answer stands for these changes (a re-check would leave the uploads out).
    const h = held.current;
    if (h?.full && h.for === changes && h.nonce === nonce) return;
    const mine = ++seq.current;
    if (!source || !ins || changes.length === 0 || !enabled) return;
    const timer = setTimeout(async () => {
      const { changes: some, left } = checkable(changes, uploaded);
      if (some === null) {
        if (mine === seq.current) setState({ for: changes, nonce, check: null, error: null, left, deferred: true });
        return;
      }
      try {
        const edits = await toEdits(ins.files, ins.empty_dirs, some, uploaded, async (src, rel) =>
          hostPath(src as { path: string }, rel),
        );
        const check = edits.length > 0 ? await api.editCheck(editRequest(source, ins.kind, edits, keepOut !== null, null, keepOut ?? source)) : null;
        if (mine === seq.current) setState({ for: changes, nonce, check, error: null, left, nothing: edits.length === 0 && left === 0 });
      } catch (e) {
        if (mine === seq.current) setState({ for: changes, nonce, check: null, error: errorText(e), left });
      }
    }, 500);
    return () => clearTimeout(timer);
  }, [source, ins, changes, nonce, enabled, keepOut]);
  const current = state !== null && state.for === changes && state.nonce === nonce;
  /** Apply's own check, with the uploads in: the card shows it until the changes change. */
  const settle = (check: EditCheck) => {
    seq.current++;
    setState({ for: changes, nonce, check, error: null, left: 0, full: true });
  };
  return { state, current, settle };
}

/** Which ways the changes can go in; with no check, what the format allows. */
export function modes(state: CheckState, kind: string): { inPlace: boolean; rebuild: boolean } {
  const c = state.check;
  if (kind === "folder") return { inPlace: c ? c.in_place.length === 0 : true, rebuild: false };
  if (!c) return { inPlace: kind !== "ffpfsc" && kind !== "pkg", rebuild: true };
  return { inPlace: c.in_place.length === 0, rebuild: c.rebuild.length === 0 };
}

/** `want` when both work, else the one that does; null when neither (or no answer yet). */
export function chosenMode(state: CheckState | null, current: boolean, kind: string, want: Mode): Mode | null {
  if (!state || !current || state.error !== null || state.nothing) return null;
  const m = modes(state, kind);
  if (m.inPlace && m.rebuild) return want;
  return m.inPlace ? "in_place" : m.rebuild ? "rebuild" : null;
}

// Rates measured for issue #43. ponytail: fixed rates, not this device's own.
const REBUILD_PS5_PKG = 26e6; // bytes/s: a .pkg's Kraken on a PS5
const REBUILD_RATE: Record<RuntimePlatform, number> = { ps5: 60e6, host: 200e6 };

/** Issue #43: how long a rebuild takes, said before Apply. `size`: the game's bytes. */
function rebuildTime(t: Messages["edit"], platform: RuntimePlatform | null, kind: string, size: number): string | null {
  if (size <= 0) return null;
  const time = (rate: number) => prettyDuration((size / rate) * 1000);
  if (kind === "pkg") return t.rebuildTimePkg(time(REBUILD_PS5_PKG));
  if (platform === "ps5") return t.rebuildTimePs5(time(REBUILD_RATE.ps5));
  return platform ? t.rebuildTimeHost(time(REBUILD_RATE[platform])) : t.rebuildTimeAny(time(REBUILD_RATE.ps5));
}

/** Core's findings, each once; a scrolling box, so it takes focus (`label` names it). */
export const Lines = ({ lines, label }: { lines: string[]; label: string }) => (
  <ul className="rows backend edit-why" tabIndex={0} aria-label={label}>
    {[...new Set(lines)].map((l) => (
      <li key={l}>{readable(l)}</li>
    ))}
  </ul>
);

/** Edit's closing card: what Apply will do, Undo and Discard all, then the mode (In place, Rebuild needed,
 * Can't apply, Changed directly, or a choice) beside Apply. */
export function ApplyCard(props: {
  kind: string;
  /** The changes not applied yet, and how many of them won't apply. */
  n: number;
  failing: number;
  state: CheckState | null;
  current: boolean;
  want: Mode;
  onWant: (m: Mode) => void;
  /** A .pkg rebuild's Kraken level; null: the device's default. */
  level?: KrakenLevel | null;
  onLevel?: (l: KrakenLevel) => void;
  /** Keep the original (a rebuild into a new file): the switch and where the file goes. */
  keep?: { on: boolean; onChange: (on: boolean) => void; out: Output; source: string | null };
  onRetry: () => void;
  disabled?: boolean;
  /** The game's bytes, for the rebuild's time. */
  size?: number;
  /** Why nothing can be applied now (a job running, a re-read, no game): said beside Apply, in place of the mode. */
  wait?: string | null;
  /** Why Apply is off while the mode stays shown (a kept output named as the source). */
  why?: string | null;
  /** A PS4 game: the level hints say zlib. */
  ps4?: boolean;
  /** Apply can't go (`off`), or is going (`busy`: it keeps focus). */
  off: boolean;
  busy: boolean;
  onUndo: () => void;
  onDiscard: () => void;
  onApply: () => void;
  /** The uploads and Apply's error. */
  extra?: ReactNode;
}) {
  const t = useMessages().edit;
  const { state, kind, n } = props;
  const platform = usePlatform();
  const level = useKrakenLevel(props.level ?? null);
  const shown = n > 0 && !props.wait;
  const lines: SummaryLine[] = n > 0 ? [{ text: t.pending(n) }] : [];
  let choice: ReactNode = null;
  let detail: ReactNode = null;
  let done = "";
  let rebuilding = false;
  const slow = () => {
    const text = rebuildTime(t, platform, kind, props.size ?? 0);
    if (text) lines.push({ text, tone: "warn" });
  };
  if (shown && state?.error != null) {
    detail = (
      <>
        <div className="note-line block" role="alert">
          <Icon name="alert" />
          <span>
            {t.checkFailed} <span className="backend">{state.error}</span>
          </span>
        </div>
        <button className="small" onClick={props.onRetry} disabled={props.disabled}>
          {t.checkAgain}
        </button>
      </>
    );
  } else if (shown && state?.nothing) {
    done = t.nothingToChange;
    lines.push({ text: done, tone: "muted" });
  } else if (shown && state) {
    const c = state.check;
    const m = modes(state, kind);
    const sized = (v: number | null | undefined) => (v == null ? null : prettyBytes(v));
    // Nothing new inside (a delete, a rename): no size to name.
    const need = c?.needed_inside ? prettyBytes(c.needed_inside) : null;
    const free = sized(c?.free_inside);
    const inPlaceText = need && free ? t.inPlaceNeeds(need, free) : t.inPlaceText;
    const besideNeed = sized(c?.rebuild_needs);
    const besideFree = sized(c?.free_beside);
    const rebuildText = props.keep?.on
      ? besideNeed && besideFree ? t.keepNeeds(besideNeed, besideFree) : t.keepText
      : besideNeed && besideFree ? t.rebuildNeeds(besideNeed, besideFree) : t.rebuildText;
    const tag = (hue: string, text: string) => <span className={`tag ${hue}`}>{(done = text)}</span>;
    if (kind === "folder" && m.inPlace) {
      choice = tag("blue", t.changedDirectly);
      lines.push({ text: t.folderText });
    } else if (!m.inPlace && !m.rebuild) {
      choice = tag("red", t.cantApply);
      detail = <Lines lines={[...(c?.in_place ?? []), ...(kind === "folder" ? [] : (c?.rebuild ?? []))]} label={t.cantApply} />;
    } else if (m.inPlace && m.rebuild) {
      rebuilding = props.want === "rebuild";
      done = props.want === "in_place" ? t.inPlace : t.rebuild;
      choice = (
        <div className="seg formats inner" role="radiogroup" aria-label={t.modeLabel}>
          {(["in_place", "rebuild"] as const).map((v) => (
            <label key={v} className={`seg-choice mode-hue ${v === "in_place" ? "mode-green" : "mode-red"}${props.want === v ? " on" : ""}`}>
              <input
                type="radio"
                className="visually-hidden"
                name="e-mode"
                value={v}
                checked={props.want === v}
                disabled={props.disabled}
                onChange={() => props.onWant(v)}
              />
              <span className="seg-opt">{v === "in_place" ? t.inPlace : t.rebuild}</span>
            </label>
          ))}
        </div>
      );
      lines.push({ text: props.want === "in_place" ? inPlaceText : rebuildText });
      if (props.want === "rebuild") slow();
    } else if (m.inPlace) {
      choice = tag("green", t.inPlace);
      lines.push({ text: inPlaceText });
    } else {
      const noRoom = need && free && c && c.needed_inside! > c.free_inside!;
      // Every reason but the room one, which the line says.
      const why = c ? (noRoom ? c.in_place.filter((l) => !l.includes("the changes need ")) : c.in_place) : [];
      const always = kind === "ffpfsc" || kind === "pkg";
      rebuilding = true;
      choice = tag("red", t.rebuildNeeded);
      if (always) lines.push({ text: t.alwaysRebuilt });
      else if (noRoom) lines.push({ text: t.noRoom(need, free) });
      if (!always && why.length > 0) detail = <Lines lines={why} label={t.rebuildNeeded} />;
      lines.push({ text: rebuildText });
      slow();
    }
    if (state.left > 0) lines.push({ text: state.deferred ? t.decidedOnApply(state.left) : t.uploadLater(state.left), tone: "muted" });
  }
  return (
    <ClosingCard
      lines={lines}
      left={
        n > 0 && (
          <>
            {rebuilding && kind === "pkg" && props.onLevel && (
              <div className="edit-apply-detail b-scope">
                <KrakenLevelField value={level} onChange={props.onLevel} ps4={props.ps4} />
              </div>
            )}
            {rebuilding && kind !== "folder" && props.keep && (
              <div className="edit-apply-detail b-scope">
                <label className="switch">
                  <input
                    type="checkbox"
                    className="visually-hidden"
                    checked={props.keep.on}
                    disabled={props.disabled}
                    onChange={(e) => props.keep!.onChange(e.target.checked)}
                  />
                  <span className="switch-track" aria-hidden="true" />
                  <span>{t.keepOriginal}</span>
                </label>
                {props.keep.on && (
                  <>
                    <OutputField out={props.keep.out} source={props.keep.source} prefix="e" />
                    <div className="field build-generate">
                      <GenerateSwitch out={props.keep.out} source={props.keep.source} />
                    </div>
                  </>
                )}
              </div>
            )}
            {(detail || props.extra) && (
              <div className="edit-apply-detail">
                {detail}
                {props.extra}
              </div>
            )}
            <span className="edit-apply-left">
              <button className="small" onClick={props.onUndo} disabled={props.disabled} title={t.undoTip}>
                <Icon name="undo" />
                {t.undo}
              </button>
              <button className="small danger" onClick={props.onDiscard} disabled={props.disabled} title={t.discardTip}>
                <Icon name="x" />
                {t.discard}
              </button>
              {/* Always there while a check can run, so a screen reader hears "Checking" and then the answer (`done`, shown beside Apply). */}
              {shown && (
                <span className={props.current ? "visually-hidden" : "muted"} role="status">
                  {props.current ? done : t.checking}
                </span>
              )}
            </span>
          </>
        )
      }
      primary={
        <>
          {choice}
          <button className="primary" onClick={props.onApply} disabled={n === 0 || props.off} aria-disabled={props.busy || undefined} title={t.applyTip}>
            <Icon name="check" />
            {t.applyChanges(n)}
          </button>
        </>
      }
      reason={props.wait ?? props.why ?? (n === 0 ? t.noChanges : props.failing > 0 ? t.willNotApply(props.failing) : undefined)}
    />
  );
}

/** "Apply N changes?" (Cancel focused); true: apply. */
export function confirmApply(o: { n: number; mode: Mode; folder: boolean; name: string; restores: boolean; keep: string | null }): Promise<boolean> {
  return new Promise((resolve) => {
    let yes = false;
    openOverlay(
      (close) => (
        <ApplyDialog
          {...o}
          close={close}
          onYes={() => {
            yes = true;
            close();
          }}
        />
      ),
      () => resolve(yes),
    );
  });
}

function ApplyDialog(props: {
  n: number;
  mode: Mode;
  folder: boolean;
  name: string;
  restores: boolean;
  keep: string | null;
  close: () => void;
  onYes: () => void;
}) {
  const t = useMessages().edit;
  const name = <span className="path">{props.name}</span>;
  return (
    <Modal close={props.close} className="modal card" role="alertdialog" labelledBy="ap-title" describedBy="ap-text">
      <div className="modal-head">
        <span className="head-icon warn">
          <Icon name="warn" />
        </span>
        <h2 id="ap-title">{t.applyTitle(props.n)}</h2>
      </div>
      <div id="ap-text">
        <p>
          {props.mode === "rebuild" && props.keep !== null
            ? t.applyKeep(<span className="path">{props.keep}</span>, name)
            : props.mode === "rebuild"
              ? t.applyRebuild(name)
              : t.applyInPlace(name)}
        </p>
        {props.restores && <p className="muted">{t.applyRestores}</p>}
        <p className="muted">{props.folder ? t.closeFolder : t.closeImage}</p>
      </div>
      <div className="row end">
        <button autoFocus onClick={props.close}>
          {t.cancel}
        </button>
        <button className="primary" onClick={props.onYes}>
          {t.apply}
        </button>
      </div>
    </Modal>
  );
}

/** Uploads in progress (web page, on Apply): which file, how much, a bar; Cancel stops them. */
export function UploadLine(props: { i: number; n: number; sent: number; total: number; onCancel: () => void }) {
  const t = useMessages().edit;
  return (
    <div className="upload-line">
      <progress value={props.sent} max={Math.max(props.total, 1)} aria-label={t.uploadLabel} />
      {/* Announced once per file; the bytes change on every progress event. */}
      <span className="visually-hidden" role="status">
        {t.uploadingFile(props.i, props.n)}
      </span>
      <div className="row nowrap">
        <span className="muted grow">
          {t.uploading(props.i, props.n, prettyBytes(props.sent), prettyBytes(props.total))}
        </span>
        <button className="small" onClick={props.onCancel}>
          {t.cancel}
        </button>
      </div>
    </div>
  );
}
