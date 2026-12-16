// Restore metadata: Sony's sce_sys files beside the game's (a preview job), then the chosen ones restored as an edit job.

import { useEffect, useRef, useState } from "react";

import { pick, prettyBytes, type MetadataFile } from "../api";
import type { SummaryLine } from "../build/steps";
import { dirname, isNas, isPeer, Modal, openOverlay } from "../common";
import { editRequest } from "../EditApply";
import { useMessages } from "../i18n";
import { Icon } from "../icons";
import { ClosingCard, readRequest, ToolEmpty, ToolHeader, useToolJob, type ToolProps } from "./parts";
import { useRevision } from "./store";

export function Metadata(p: ToolProps) {
  const messages = useMessages();
  const t = messages.wbMetadata;
  const source = p.source;
  const [files, setFiles] = useState<MetadataFile[] | null>(null);
  const [chosen, setChosen] = useState<string[]>([]);
  const [url, setUrl] = useState("");
  const [keepRuntime, setKeepRuntime] = useState(true);
  const [restored, setRestored] = useState(false);
  const run = useToolJob(p.dispatch, (report) => {
    // A preview answers with the files; a restore changed them, so the old list is dropped.
    setFiles(report.metadata ?? null);
    setChosen(report.metadata?.filter((f) => f.differs).map((f) => f.path) ?? []);
    setRestored(!report.metadata);
  });

  // A job wrote the game since the preview: its sizes and choices are of the old files, so it is asked again.
  const revision = useRevision(source);
  useEffect(() => {
    setFiles(null);
    setChosen([]);
  }, [revision]);
  const latest = useRef(revision);
  latest.current = revision;

  const picked = files?.filter((f) => chosen.includes(f.path)) ?? [];
  const kind = p.ins?.kind;
  const e = messages.edit;
  // A restore is an edit job: core refuses these sources. A preview reads any of them.
  const readOnly = isNas(source) ? e.nasNote : isPeer(source) ? e.peerNote : p.ins?.ps4_kind ? e.ps4Note : p.ins?.patch ? e.patchNote : p.ins?.archive ? e.archiveNote : undefined;
  const request = (more: { preview?: boolean; only?: string[] }) =>
    source &&
    kind &&
    run.start({
      ...(more.preview ? readRequest(source, p.password, { output: source }) : editRequest(source, kind, [], false)),
      recover_metadata: { url: url.trim() || null, original_runtime: !keepRuntime, ...more },
    });
  const restore = async () => {
    const was = revision;
    if ((await confirmRestore(picked.length, kind === "folder")) && was === latest.current) request({ only: picked.map((f) => f.path) });
  };
  // The old preview is for another link.
  const change = (v: string) => {
    setUrl(v);
    setFiles(null);
  };
  const link = url.trim();
  const localPkg = /_sc\.pkg$/i.test(link) && !/^https?:\/\//i.test(link);
  const bytes = (n: number | null) => (n === null ? "—" : prettyBytes(n));
  const reason = !source
    ? t.pickFirst
    : files && picked.length === 0
      ? files.some((f) => f.differs)
        ? t.noFile
        : t.allSame
      : files
        ? readOnly
        : undefined;

  const lines: SummaryLine[] = source
    ? [
        ...(files
          ? [
              { text: picked.length ? t.restores(picked.length, picked.map((f) => f.path).join(", ")) : t.noFile },
              { text: t.downloads(prettyBytes(picked.reduce((n, f) => n + (f.sony ?? 0), 0))) },
            ]
          : [{ text: t.compares }]),
        { text: keepRuntime ? t.keepsRuntime : t.originalRuntime },
      ]
    : [];

  return (
    <>
      <ToolHeader tool="metadata" ins={p.ins} source={source} onBack={p.back} onPick={p.pick} />
      {!source ? (
        <ToolEmpty onPick={p.pick} text={messages.workbench.tools.metadata.empty} tool="metadata" />
      ) : (
        <section className="card" aria-labelledby="wb-meta-h">
          <div className="card-head">
            <h2 id="wb-meta-h">{t.title}</h2>
          </div>
          {!files ? (
            <p className="muted">{restored ? t.restored : t.none}</p>
          ) : (
            <ul className="wb-rows wb-meta">
              <li className="frow mhead muted wb-small">
                <span className="txt">{t.file}</span>
                <span className="col num">{t.inGame}</span>
                <span className="col num">{t.onSony}</span>
                <span className="col narrow">
                  <span className="visually-hidden">{t.state}</span>
                </span>
              </li>
              {files.map((f) => (
                <li key={f.path} className="frow">
                  {f.differs && (
                    <input
                      type="checkbox"
                      id={`wb-meta-${f.path}`}
                      checked={chosen.includes(f.path)}
                      disabled={run.running}
                      onChange={(e) => setChosen((c) => (e.target.checked ? [...c, f.path] : c.filter((x) => x !== f.path)))}
                    />
                  )}
                  <label className="txt" htmlFor={f.differs ? `wb-meta-${f.path}` : undefined}>
                    <span className="path mono">{f.path}</span>
                  </label>
                  <span className="col num" data-label={t.inGame}>
                    {bytes(f.game)}
                  </span>
                  <span className="col num" data-label={t.onSony}>
                    {bytes(f.sony)}
                  </span>
                  <span className="col narrow">
                    <span className={`tag ${f.differs ? "amber" : ""}`}>{f.differs ? t.differs : t.same}</span>
                  </span>
                </li>
              ))}
            </ul>
          )}
          <div className="field">
            <label htmlFor="wb-meta-link">{t.link}</label>
            <div className="row">
              <input
                type="text"
                id="wb-meta-link"
                className="grow"
                value={url}
                placeholder={t.linkPlaceholder}
                disabled={run.running}
                onChange={(e) => change(e.target.value)}
              />
              <button
                type="button"
                className="small"
                disabled={run.running}
                onClick={async () => {
                  const path = await pick({ directory: false, title: t.pickTitle, extensions: ["xml", "json", "pkg"], start: dirname(source) });
                  if (path !== null) change(path);
                }}
              >
                <Icon name="file" />
                {messages.common.pickButton}
              </button>
            </div>
            <label className="wb-check">
              <input
                type="checkbox"
                checked={keepRuntime}
                disabled={run.running}
                onChange={(e) => {
                  setKeepRuntime(e.target.checked);
                  // param.json is compared with or without the runtime keys: the list is for the other choice.
                  setFiles(null);
                }}
              />
              {t.keepRuntime}
            </label>
            <p className="note-line wb-note">
              <Icon name="info" />
              <span>{t.bytesNote}</span>
            </p>
          </div>
        </section>
      )}
      <ClosingCard
        lines={lines}
        space={source && !localPkg ? t.needsInternet : undefined}
        reason={reason}
        run={{ ...run, label: t.running, failed: t.failed }}
        left={
          files ? (
            <button type="button" onClick={() => request({ preview: true })}>
              <Icon name="refresh" />
              {t.again}
            </button>
          ) : undefined
        }
        primary={
          files ? (
            <button type="button" className="primary" disabled={picked.length === 0 || !!readOnly} onClick={() => void restore()}>
              {t.restore(picked.length)}
            </button>
          ) : (
            <button type="button" className="primary" disabled={!source || !kind} onClick={() => request({ preview: true })}>
              <Icon name="download" />
              {t.compare}
            </button>
          )
        }
      />
    </>
  );
}

/** "Restore N files?" (Cancel focused); true: restore. */
function confirmRestore(n: number, folder: boolean): Promise<boolean> {
  return new Promise((resolve) => {
    let yes = false;
    openOverlay(
      (close) => <RestoreDialog n={n} folder={folder} close={close} onYes={() => ((yes = true), close())} />,
      () => resolve(yes),
    );
  });
}

function RestoreDialog(props: { n: number; folder: boolean; close: () => void; onYes: () => void }) {
  const messages = useMessages();
  const t = messages.wbMetadata;
  return (
    <Modal close={props.close} className="modal card" role="alertdialog" labelledBy="wb-meta-title" describedBy="wb-meta-text">
      <div className="modal-head">
        <span className="head-icon warn">
          <Icon name="warn" />
        </span>
        <h2 id="wb-meta-title">{t.confirmTitle(props.n)}</h2>
      </div>
      <p id="wb-meta-text">{props.folder ? t.confirmFolder : t.confirmImage}</p>
      <div className="row end">
        <button autoFocus onClick={props.close}>
          {messages.jobs.cancel}
        </button>
        <button className="primary" onClick={props.onYes}>
          {t.restore(props.n)}
        </button>
      </div>
    </Modal>
  );
}
