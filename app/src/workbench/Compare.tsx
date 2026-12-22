// Compare: what differs between the picked game (A) and a second copy (B), by size or by content.

import { useMemo, useState } from "react";

import { prettyBytes, type CompareEntry, type Comparison } from "../api";
import type { SummaryLine } from "../build/steps";
import { pickSource } from "../common";
import { num, useMessages } from "../i18n";
import { Icon } from "../icons";
import { readable } from "../peers";
import { ClosingCard, readRequest, ToolEmpty, ToolHeader, useToolJob, type ToolProps } from "./parts";

// ponytail: the first rows only, the filter narrows them; a virtual list if people read past these.
const SHOWN = 500;

const TAG: Record<CompareEntry["status"], string> = { added: "green", removed: "red", changed: "blue" };

export function Compare(p: ToolProps) {
  const messages = useMessages();
  const t = messages.wbCompare;
  const [b, setB] = useState<string | null>(null);
  const [full, setFull] = useState(false);
  const [cmp, setCmp] = useState<Comparison | null>(null);
  const [filter, setFilter] = useState("");
  const [changedOnly, setChangedOnly] = useState(false);
  const run = useToolJob(p.dispatch, (report) => report.compare && setCmp(report.compare));
  const source = p.source;
  const rows = useMemo(() => {
    const needle = filter.trim().toLowerCase();
    return (cmp?.entries ?? []).filter(
      (e) => (!changedOnly || e.status === "changed") && (!needle || e.path.toLowerCase().includes(needle)),
    );
  }, [cmp, filter, changedOnly]);

  const tile = (label: string, n: number, bytes?: number) => (
    <div className="tile">
      <dt>{label}</dt>
      <dd>{messages.common.files(n) + (bytes === undefined ? "" : `, ${prettyBytes(bytes)}`)}</dd>
    </div>
  );
  const delta = (e: CompareEntry) => {
    if (e.status !== "changed" || e.a === null || e.b === null || e.a === e.b) return null;
    const d = e.b - e.a;
    return <span className={`col num delta ${d > 0 ? "plus" : "minus"}`}>{(d > 0 ? "+" : "−") + prettyBytes(Math.abs(d))}</span>;
  };
  const reason = !source ? t.pickFirst : !b ? t.pickB : b === source ? t.samePath : undefined;
  const lines: SummaryLine[] = source
    ? [
        { text: t.path(t.a, readable(source)) },
        { text: b ? t.path(t.b, readable(b)) : t.noB, tone: b ? undefined : "muted" },
        { text: full ? t.fullLine : t.fastLine },
      ]
    : [];

  return (
    <>
      <ToolHeader tool="compare" ins={p.ins} source={source} onBack={p.back} onPick={p.pick} />
      {!source ? (
        <ToolEmpty onPick={p.pick} text={messages.workbench.tools.compare.empty} tool="compare" />
      ) : (
        <section className="card" aria-label={t.games}>
          <div className="vs">
            <div className="vs-path">
              <span className="tag">{t.a}</span>
              <span className="path mono grow">{readable(source)}</span>
            </div>
            <div className="vs-path">
              <span className="tag">{t.b}</span>
              <span className={`path grow ${b ? "mono" : "muted"}`}>{b ? readable(b) : t.noB}</span>
            </div>
            <button type="button" className="small" disabled={run.running} onClick={() => void pickSource((path) => setB(path), false)}>
              <Icon name="folder" />
              {t.pickBButton}
            </button>
            <span className="seg" role="group" aria-label={t.how}>
              {[false, true].map((f) => (
                <button
                  key={String(f)}
                  type="button"
                  className="seg-opt"
                  aria-pressed={full === f}
                  title={f ? t.fullTitle : t.fastTitle}
                  disabled={run.running}
                  onClick={() => setFull(f)}
                >
                  {f ? t.full : t.fast}
                </button>
              ))}
            </span>
          </div>
          {cmp && (
            <>
              <p className="muted wb-small wb-note">{t.result(readable(cmp.other), cmp.full)}</p>
              <dl className="tiles wb-tiles">
                {tile(t.added, cmp.added, cmp.added_bytes)}
                {tile(t.removed, cmp.removed, cmp.removed_bytes)}
                {tile(t.changed, cmp.changed)}
                {tile(t.same, cmp.same)}
              </dl>
            </>
          )}
        </section>
      )}
      {source && cmp && (
        <section className="card" aria-labelledby="wb-cmp-h">
          <div className="card-head">
            <h2 id="wb-cmp-h">{t.differences}</h2>
            <label className="wb-check">
              <input type="checkbox" checked={changedOnly} onChange={(e) => setChangedOnly(e.target.checked)} />
              {t.changedOnly}
            </label>
          </div>
          {cmp.entries.length === 0 ? (
            <p className="muted">{t.identical}</p>
          ) : (
            <>
              <input
                type="search"
                className="wb-filter"
                value={filter}
                onChange={(e) => setFilter(e.target.value)}
                placeholder={t.filter}
                aria-label={t.filterLabel}
              />
              <p className="muted wb-small wb-note" role="status">
                {t.shown(num(Math.min(rows.length, SHOWN)), num(rows.length))}
                {cmp.truncated && ` ${t.truncated(num(cmp.entries.length))}`}
              </p>
              <ul className="wb-rows wb-note">
                {rows.slice(0, SHOWN).map((e) => (
                  <li key={e.path} className="frow">
                    <span className="col narrow">
                      <span className={`tag ${TAG[e.status]}`}>{t.status[e.status]}</span>
                    </span>
                    <span className="txt">
                      <span className="path mono">{e.path}</span>
                    </span>
                    <span className="col num">{prettyBytes(e.b ?? e.a ?? 0)}</span>
                    {delta(e) ?? <span className="col num" />}
                  </li>
                ))}
              </ul>
            </>
          )}
        </section>
      )}
      <ClosingCard
        lines={lines}
        space={source ? t.nothing : undefined}
        reason={reason}
        run={{ ...run, label: t.running, failed: t.failed }}
        primary={
          <button
            type="button"
            className="primary"
            disabled={!!reason}
            onClick={() => source && b && run.start(readRequest(source, p.password, { compare: b, full_verify: full }))}
          >
            <Icon name="refresh" />
            {t.compare}
          </button>
        }
      />
    </>
  );
}
