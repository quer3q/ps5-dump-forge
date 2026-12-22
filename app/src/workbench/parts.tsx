// What every Workbench tool is built from: its header, its no-game card and its closing card.

import { useEffect, useId, useState, type CSSProperties, type ReactNode } from "react";

import { api, errorText, type ConvertRequest, type Inspection, type JobId, type JobReport } from "../api";
import type { SummaryLine } from "../build/steps";
import { basename, Prose } from "../common";
import type { Pending } from "../EditChanges";
import { gameTitle, useMessages } from "../i18n";
import { Icon, type IconName } from "../icons";
import { isCancelled, type Action, type Job } from "../jobs";
import { useLiveJob } from "./store";
import "./workbench.css";

export type ToolId = "edit" | "dlc" | "check" | "compare" | "languages" | "metadata" | "patch" | "makepatch";

/** Every tool, in hub order; `group`: its column of the hub (Edit files has its own card). */
export const TOOL: Record<ToolId, { icon: IconName; group?: "check" | "change" | "package"; buildChips?: boolean }> = {
  edit: { icon: "pencil" },
  check: { icon: "checkCircle", group: "check" },
  compare: { icon: "scale", group: "check" },
  languages: { icon: "globe", group: "change" },
  metadata: { icon: "download", group: "change" },
  makepatch: { icon: "package", group: "package", buildChips: true },
  patch: { icon: "package", group: "package", buildChips: true },
  dlc: { icon: "package", group: "package" },
};

/** The game Edit files loaded, for every tool. */
export interface Game {
  source: string | null;
  ins: Inspection | null;
  /** Why it didn't load. */
  error: string | null;
  /** The password its archive opened with. */
  password: string | null;
  /** Edit files' changes not applied yet. */
  pending: readonly Pending[];
}

export interface ToolProps extends Omit<Game, "error"> {
  visible: boolean;
  pick(): void;
  back(): void;
  open(tool: ToolId): void;
  /** Opens Build on the picked game. */
  build(): void;
  /** The settled list: no progress in it. */
  jobs: Job[];
  dispatch: (a: Action) => void;
}

/** A request of `source` alone; core ignores `format` and `output` for a check, a compare and an edit. */
export const readRequest = (source: string, password: string | null, more: Partial<ConvertRequest>): ConvertRequest => ({
  source,
  format: "folder",
  output: "",
  compression_threads: null,
  inner: null,
  remove_backport: false,
  full_verify: false,
  ...(password !== null && { archive_password: password }),
  ...more,
});

/** Starts one job of a tool and follows it, progress included; `onDone` gets its report.
 * ponytail: a job that leaves the list unfinished (a restarted server) keeps the tool busy until another game is picked. */
export function useToolJob(dispatch: (a: Action) => void, onDone: (report: JobReport) => void) {
  const [id, setId] = useState<JobId | null>(null);
  const [starting, setStarting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const job = useLiveJob(id);
  useEffect(() => {
    if (!job?.result) return;
    setId(null);
    if ("Ok" in job.result) onDone(job.result.Ok);
    else if (!isCancelled(job)) setError(job.result.Err);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [job?.result]);
  const start = async (request: ConvertRequest) => {
    if (starting || id !== null) return;
    setStarting(true);
    setError(null);
    try {
      const started = await api.startJob(request);
      dispatch({ type: "started", id: started, request });
      setId(started);
    } catch (e) {
      setError(errorText(e));
    } finally {
      setStarting(false);
    }
  };
  const cancel = () => {
    if (id !== null) api.cancelJob(id).catch((e) => setError(errorText(e)));
  };
  return { running: starting || id !== null, job, error, start, cancel };
}
export type ToolRun = ReturnType<typeof useToolJob>;

/** The running job's bar and percent, for a closing card's left side. */
function Running(props: { job: Job | undefined; label: string }) {
  const pct = Math.floor(100 * (props.job?.shown ?? 0));
  return (
    <span className="wb-run">
      <span className="segbar" role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={pct} aria-label={props.label}>
        <span className="segbar-seg now alive" style={{ "--p": pct / 100 } as CSSProperties} />
      </span>
      <span className="muted">
        {props.label} {pct}%
      </span>
    </span>
  );
}

/** Back to the hub, the tool's name (focused when the tool opens) and the game every tool works on. */
export function ToolHeader(props: {
  tool: ToolId;
  ins: Inspection | null;
  source: string | null;
  onBack: () => void;
  onPick: () => void;
  extra?: ReactNode;
}) {
  const messages = useMessages();
  const t = messages.workbench;
  const { ins, source } = props;
  return (
    <header className="tool-head">
      <button type="button" className="small back" onClick={props.onBack}>
        <Icon name="chevron" />
        {t.title}
      </button>
      <h2 id={`wb-head-${props.tool}`} tabIndex={-1}>
        <span className="head-icon">
          <Icon name={TOOL[props.tool].icon} />
        </span>
        {t.tools[props.tool].name}
      </h2>
      <span className="game-chip">
        {ins?.cover ? (
          <img className="thumb" src={ins.cover} alt="" />
        ) : (
          <span className="thumb" aria-hidden="true">
            <Icon name="disc" />
          </span>
        )}
        {source ? (
          <>
            <b>{(ins && (gameTitle(ins.title_names, ins.title_name) ?? ins.title_id)) || basename(source)}</b>
            {ins?.title_id && <span className="mono">{ins.title_id}</span>}
          </>
        ) : (
          <span className="muted">{t.noGame}</span>
        )}
        <button type="button" className="link" onClick={props.onPick}>
          {source ? t.change : messages.common.pickButton}
        </button>
      </span>
      {props.extra}
    </header>
  );
}

/** No game picked: a tool's card (`tool` gives the icon), or the hub's with its `note`. */
export function ToolEmpty(props: { onPick: () => void; text?: string; note?: string; tool?: ToolId }) {
  const t = useMessages().workbench;
  return (
    <section className="card" aria-label={t.noGamePicked}>
      <div className="empty">
        <span className="empty-icon">
          <Icon name={props.tool ? TOOL[props.tool].icon : "disc"} />
        </span>
        {props.text && <p className="empty-title">{props.text}</p>}
        {props.note && <p className="muted">{props.note}</p>}
        <button type="button" className="primary" onClick={props.onPick}>
          <Icon name="folder" />
          {t.pickGame}
        </button>
      </div>
    </section>
  );
}

/** Build's Summary card: what the operation will do, then its buttons, the primary at the end; `reason` says why it is off.
 * `run`: the tool's job; while it runs its bar and Cancel stand in for `left` and `primary`, its error is the last line. */
export function ClosingCard(props: {
  title?: string;
  lines: SummaryLine[];
  space?: ReactNode;
  left?: ReactNode;
  primary: ReactNode;
  reason?: string;
  run?: ToolRun & { label: string; failed: (why: string) => string };
}) {
  const messages = useMessages();
  const t = messages.workbench;
  const id = useId();
  const { run } = props;
  const lines: SummaryLine[] = run?.error ? [...props.lines, { text: run.failed(run.error), tone: "warn" }] : props.lines;
  const reason = run?.running ? undefined : props.reason;
  return (
    <section className="card build-step" aria-labelledby={`${id}-h`}>
      <div className="build-step-head">
        <h3 id={`${id}-h`}>{props.title ?? t.summary}</h3>
      </div>
      {lines.length > 0 && (
        <ul className="build-summary">
          {lines.map((l, i) => (
            <li key={i} className={l.tone}>
              {typeof l.text === "string" ? <Prose text={l.text} /> : l.text}
            </li>
          ))}
        </ul>
      )}
      {props.space && (
        <p className="build-space muted">
          <Icon name="info" />
          <span>{props.space}</span>
        </p>
      )}
      <div className="build-row">
        {run?.running ? <Running job={run.job} label={run.label} /> : props.left}
        {/* The group carries the reason, so it is read with the disabled button inside. */}
        <span className="build-go" role="group" aria-describedby={reason ? `${id}-why` : undefined}>
          {reason && (
            <span className="note-line" id={`${id}-why`}>
              <Icon name="info" />
              <span>{reason}</span>
            </span>
          )}
          {run?.running ? (
            <button type="button" onClick={run.cancel}>
              {messages.jobs.cancel}
            </button>
          ) : (
            props.primary
          )}
        </span>
      </div>
    </section>
  );
}
