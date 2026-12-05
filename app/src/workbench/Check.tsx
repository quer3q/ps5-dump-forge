// Dump check: a read-only job over every file of the game; its findings, grouped.

import { useState } from "react";

import type { CheckFinding } from "../api";
import { size } from "../build/formats";
import type { SummaryLine } from "../build/steps";
import { dateTime, useMessages } from "../i18n";
import { Icon } from "../icons";
import { ClosingCard, readRequest, ToolEmpty, ToolHeader, useToolJob, type ToolProps } from "./parts";
import { queueEdits, setCheck, useCheck } from "./store";

export function Check(p: ToolProps) {
  const messages = useMessages();
  const t = messages.wbCheck;
  const source = p.source;
  const pending = p.pending.length;
  const checked = useCheck(source);
  const [refused, setRefused] = useState(false);
  const run = useToolJob(p.dispatch, (report) => {
    setRefused(false);
    if (source && report.dump_check) setCheck(source, report.dump_check, Date.now(), pending);
  });
  const header = <ToolHeader tool="check" ins={p.ins} source={source} onBack={p.back} onPick={p.pick} />;
  const c = checked?.check;
  const lines: SummaryLine[] = source
    ? [
        { text: c ? t.readsN(messages.common.files(c.files), size(c.bytes)) : t.reads },
        ...(pending > 0 ? [{ text: t.pendingLine(pending), tone: "warn" } as const] : []),
      ]
    : [];

  const side = (f: CheckFinding) => {
    const fix = f.fix;
    if (fix)
      // Pending in Edit files as long as its list holds this very rename.
      return fix.op === "rename" && p.pending.some((e) => e.op === "rename" && e.from === fix.from && e.to === fix.to) ? (
        <button type="button" className="small" onClick={() => p.open("edit")}>
          {t.renamePending}
        </button>
      ) : (
        <button
          type="button"
          className="small"
          onClick={() => setRefused(!queueEdits([fix]))}
        >
          {t.addRename}
        </button>
      );
    if (f.kind === "unreadable")
      return (
        <button type="button" className="small" onClick={() => p.open("compare")}>
          {t.compareCopy}
        </button>
      );
    if (f.kind === "unsigned") return <span className="tag">{t.fixedByConversion}</span>;
    return null;
  };

  const group = (level: CheckFinding["level"]) => {
    const list = c?.findings.filter((f) => f.level === level) ?? [];
    if (list.length === 0) return null;
    const bad = level === "problem";
    return (
      <>
        <div className="group-head">
          <span className={bad ? "bad" : "warn"}>
            <Icon name={bad ? "alert" : "warn"} />
          </span>
          <h3>{bad ? t.problems : t.warnings}</h3>
          <span className="tag">{list.length}</span>
        </div>
        <ul className="wb-rows">
          {list.map((f, i) => (
            <li key={i} className={`frow ${bad ? "block" : "warnrow"}`}>
              <span className="txt">
                <span className="what">{t.what[f.kind] ?? f.kind}</span>
                {f.path && <span className="path mono">{f.path}</span>}
                <span className="why">{f.detail}</span>
              </span>
              <span className="side">{side(f)}</span>
            </li>
          ))}
        </ul>
      </>
    );
  };

  return (
    <>
      {header}
      {!source ? (
        <ToolEmpty onPick={p.pick} text={messages.workbench.tools.check.empty} tool="check" />
      ) : (
        <section className="card" aria-labelledby="wb-check-h">
          <div className="card-head">
            <h2 id="wb-check-h">{t.last}</h2>
            {checked && c && (
              <>
                <span className="muted wb-small">
                  {t.when(dateTime(checked.at), messages.common.files(c.files), size(c.bytes))}
                </span>
                {checked.stale ? (
                  <span className="tag amber">{t.changedSince}</span>
                ) : (
                  pending > 0 && <span className="tag amber">{t.outOfDate(pending)}</span>
                )}
              </>
            )}
          </div>
          {!c && <p className="muted">{t.none}</p>}
          {refused && (
            <p className="note-line wb-note" role="alert">
              <Icon name="info" />
              <span>{t.cantQueue}</span>
            </p>
          )}
          {group("problem")}
          {group("warning")}
          {c?.truncated && (
            <p className="note-line wb-note">
              <Icon name="info" />
              <span>{t.truncated}</span>
            </p>
          )}
          {c && c.passed.length > 0 && (
            <>
              <div className="group-head">
                <span className="good">
                  <Icon name="checkCircle" />
                </span>
                <h3>{t.passed}</h3>
                <span className="tag">{c.passed.length}</span>
              </div>
              <ul className="wb-rows">
                {c.passed.map((k) => (
                  <li key={k} className="frow">
                    <span className="txt">
                      <span className="what">{t.pass[k]?.what ?? k}</span>
                      <span className="why">{t.pass[k]?.why}</span>
                    </span>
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
        reason={source ? undefined : t.pickFirst}
        run={{ ...run, label: t.running, failed: t.failed }}
        primary={
          <button
            type="button"
            className="primary"
            disabled={!source}
            onClick={() => source && run.start(readRequest(source, p.password, { check: true }))}
          >
            <Icon name="refresh" />
            {t.run}
          </button>
        }
      />
    </>
  );
}
