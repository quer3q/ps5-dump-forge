// Workbench's DLC packages: an FPKG of its own for each chosen DLC of the game's dlc_emu.ini, one job.

import { useState } from "react";

import { api, buildable, errorText, pick } from "../api";
import { size } from "../build/formats";
import type { SummaryLine } from "../build/steps";
import { dirname, Dots, useFreeSpace, usePeerPath } from "../common";
import { useMessages } from "../i18n";
import { Icon } from "../icons";
import { ClosingCard, readRequest, ToolEmpty, ToolHeader, type ToolProps } from "./parts";

/** A [PSAC] or [PSAL] entry: core can package it. */

export function Dlc(p: ToolProps) {
  const messages = useMessages();
  const t = messages.wbDlc;
  const shown = usePeerPath();
  const { source, ins } = p;
  const dlcs = ins?.dlcs ?? [];
  // The DLC unchecked: every buildable one starts chosen.
  const [skipped, setSkipped] = useState<string[]>([]);
  const chosen = dlcs.filter((d) => buildable(d) && !skipped.includes(d.content_id));
  const bytes = chosen.reduce((s, d) => s + (d.folder ? d.bytes : 0), 0);
  /** null: beside the game. */
  const [picked, setPicked] = useState<string | null>(null);
  const dir = picked ?? (source ? dirname(source) : "");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [queued, setQueued] = useState(false);

  const free = useFreeSpace(p.visible ? dir : "");

  const header = <ToolHeader tool="dlc" ins={ins} source={source} onBack={p.back} onPick={p.pick} />;
  const choose = async () => {
    const to = await pick({ directory: true, title: t.pickTitle, start: dir || undefined, devices: true });
    if (to !== null) setPicked(to);
  };
  const build = async () => {
    if (!source || !dir || chosen.length === 0 || busy) return;
    setError(null);
    setBusy(true);
    const request = readRequest(source, p.password, { format: "pkg", output: dir, lz4: null, dlc: chosen.map((d) => d.content_id) });
    try {
      p.dispatch({ type: "started", id: await api.startJob(request), request });
      setQueued(true);
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(false);
    }
  };
  const reason = !source ? t.pickFirst : chosen.length === 0 ? t.chooseFirst : undefined;
  const lines: SummaryLine[] = source
    ? [
        { text: chosen.length ? t.sumList(chosen.length, chosen.map((d) => d.name ?? d.label).join(", ")) : t.sumNone },
        { text: t.sumInto(shown(dir)) },
        { text: t.sumStays },
        ...(queued ? [{ text: messages.build.queued, tone: "muted" } as const] : []),
      ]
    : [];
  const closing = (
    <ClosingCard
      lines={lines}
      space={source && chosen.length > 0 ? t.space(size(bytes), free === null ? null : size(free), shown(dir)) : undefined}
      left={
        error && (
          <p className="bad backend" role="alert">
            {error}
          </p>
        )
      }
      reason={reason}
      primary={
        <button type="button" className="primary" disabled={!!reason} aria-busy={busy || undefined} onClick={() => void build()}>
          <Icon name="package" />
          {chosen.length ? t.go(chosen.length) : t.goNone}
          {busy && <Dots />}
        </button>
      }
    />
  );
  if (!source)
    return (
      <>
        {header}
        <ToolEmpty onPick={p.pick} text={messages.workbench.tools.dlc.empty} tool="dlc" />
        {closing}
      </>
    );
  const toggle = (id: string, on: boolean) => {
    setQueued(false);
    setSkipped(on ? skipped.filter((x) => x !== id) : [...skipped, id]);
  };
  return (
    <>
      {header}
      <section className="card" aria-labelledby="wb-dlc-h">
        <div className="card-head">
          <h2 id="wb-dlc-h">{t.heading}</h2>
          {dlcs.length > 0 && <span className="muted dlc-count">{t.count(chosen.length, dlcs.length, size(bytes))}</span>}
        </div>
        <p className="note-line muted dlc-lead">
          <Icon name="info" />
          <span>{dlcs.length > 0 ? t.lead : t.none}</span>
        </p>
        {dlcs.length > 0 && (
          <ul className="dlc-rows">
            {dlcs.map((d) => (
              <li key={d.content_id}>
                <input
                  type="checkbox"
                  id={`wb-dlc-${d.content_id}`}
                  checked={chosen.includes(d)}
                  disabled={!buildable(d)}
                  onChange={(e) => toggle(d.content_id, e.target.checked)}
                />
                <label htmlFor={`wb-dlc-${d.content_id}`}>
                  <b>{d.name ?? d.label}</b>
                  <code className="mono">{d.content_id}</code>
                </label>
                {d.section && <span className="tag violet">[{d.section}]</span>}
                <span className="dlc-what">
                  {!buildable(d) ? t.notBuildable : d.folder ? t.content(size(d.bytes)) : d.emulated === "NO_EXTRA_DATA" ? t.licenceNoData : t.licence}
                </span>
              </li>
            ))}
          </ul>
        )}
        <div className="field">
          <span className="label">{t.output}</span>
          <div className="row">
            <span className="out-box path grow">{shown(dir)}</span>
            <button type="button" className="small" onClick={() => void choose()}>
              <Icon name="folder" />
              {messages.common.pickButton}
            </button>
            {picked !== null && (
              <button type="button" className="small" onClick={() => setPicked(null)}>
                {t.sameFolder}
              </button>
            )}
          </div>
          <p className="note-line muted">
            <Icon name="info" />
            <span>{t.note}</span>
          </p>
        </div>
      </section>
      {closing}
    </>
  );
}
