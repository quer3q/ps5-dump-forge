// Languages: the files of each declared language; the ones unticked go to Edit files as deletions or to Build as files to leave out.

import { useEffect, useRef, useState } from "react";

import { api, errorText, type LanguageReport } from "../api";
import { size } from "../build/formats";
import { num, useMessages } from "../i18n";
import { Icon } from "../icons";
import { ClosingCard, ToolEmpty, ToolHeader, type ToolProps } from "./parts";
import { queueEdits, setHandoff, useRevision } from "./store";

// ponytail: a language's first files only; a virtual list if people read past these.
const SHOWN = 200;

export function Languages(p: ToolProps) {
  const messages = useMessages();
  const t = messages.wbLanguages;
  const source = p.source;
  const [report, setReport] = useState<LanguageReport | null>(null);
  const [error, setError] = useState<string | null>(null);
  // Codes of the languages to remove; every one is kept until unticked.
  const [removed, setRemoved] = useState<string[]>([]);
  const [refused, setRefused] = useState(false);
  const seq = useRef(0);

  // Read when first shown, and again once a job that wrote this game has ended.
  const revision = useRevision(source);
  const read = useRef(-1);
  useEffect(() => {
    if (!p.visible || !source || read.current === revision) return;
    read.current = revision;
    const mine = ++seq.current;
    setError(null);
    setRefused(false);
    api.languages(source, p.password).then(
      (found) => mine === seq.current && setReport(found),
      (e) => mine === seq.current && (setReport(null), setError(errorText(e))),
    );
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [p.visible, source, revision]);

  const gone = (report?.languages ?? []).filter((l) => removed.includes(l.code));
  const files = gone.flatMap((l) => l.files.filter((f) => !f.packed));
  const bytes = files.reduce((n, f) => n + f.bytes, 0);
  const paths = files.map((f) => f.path);
  const reason = !source ? t.pickFirst : !report ? undefined : gone.length === 0 ? t.untick : files.length === 0 ? t.noLoose : undefined;
  const off = !report || files.length === 0;

  return (
    <>
      <ToolHeader
        tool="languages"
        ins={p.ins}
        source={source}
        onBack={p.back}
        onPick={p.pick}
        extra={<span className="tag orange wb-end">{messages.build.experimental}</span>}
      />
      {!source ? (
        <ToolEmpty onPick={p.pick} text={messages.workbench.tools.languages.empty} tool="languages" />
      ) : (
        <section className="card" aria-labelledby="wb-lang-h">
          <div className="card-head">
            <h2 id="wb-lang-h" className="grow">
              {t.keep}
            </h2>
            {report && <span className="muted wb-small">{t.declared(report.languages.length)}</span>}
          </div>
          {error ? (
            <p className="note-line block" role="alert">
              <Icon name="alert" />
              <span>{t.failed(error)}</span>
            </p>
          ) : !report ? (
            <p className="muted" role="status">
              {t.loading}
            </p>
          ) : (
            <>
              {report.languages.length === 0 && <p className="muted">{t.none}</p>}
              <ul className="wb-rows">
                {report.default && (
                  <li className="frow">
                    <input type="checkbox" id="wb-lang-default" checked disabled />
                    <label className="txt" htmlFor="wb-lang-default">
                      <span className="what mono">{report.default}</span>
                      <span className="why">{t.defaultWhy}</span>
                    </label>
                    <span className="col narrow">
                      <span className="tag">{t.keepTag}</span>
                    </span>
                  </li>
                )}
                {report.languages.map((l) => {
                  const out = removed.includes(l.code);
                  return (
                    <li key={l.code} className="frow">
                      <input
                        type="checkbox"
                        id={`wb-lang-${l.code}`}
                        checked={!out}
                        onChange={(e) => setRemoved((r) => (e.target.checked ? r.filter((c) => c !== l.code) : [...r, l.code]))}
                      />
                      <label className="txt" htmlFor={`wb-lang-${l.code}`}>
                        <span className="what">{l.name}</span>
                      </label>
                      <span className="col mono">{l.code}</span>
                      <span className="col num">{t.loose(size(l.bytes))}</span>
                      <span className="col narrow">
                        <span className={`tag ${out ? "red" : ""}`}>{out ? t.removeTag : t.keepTag}</span>
                      </span>
                      <details className="cand">
                        <summary>{t.candidates(l.files.length)}</summary>
                        <ul>
                          {l.files.slice(0, SHOWN).map((f) => (
                            <li key={f.path}>
                              <span className="path mono grow">{f.path}</span>
                              <span className="num">{size(f.bytes)}</span>
                              {f.packed ? <span className="tag">{t.packedTag}</span> : out && <span className="tag red">{t.deleteTag}</span>}
                            </li>
                          ))}
                          {l.files.length > SHOWN && <li className="muted">{t.more(num(l.files.length - SHOWN))}</li>}
                        </ul>
                      </details>
                    </li>
                  );
                })}
              </ul>
              {report.truncated && (
                <p className="note-line wb-note">
                  <Icon name="info" />
                  <span>{t.truncated}</span>
                </p>
              )}
            </>
          )}
          {refused && (
            <p className="note-line wb-note" role="alert">
              <Icon name="info" />
              <span>{t.cantQueue}</span>
            </p>
          )}
        </section>
      )}
      <ClosingCard
        lines={
          report
            ? [
                { text: gone.length ? t.removes(gone.length, gone.map((l) => l.name).join(", ")) : t.removesNone },
                { text: t.size(messages.common.files(files.length), size(bytes)) },
                { text: t.experimental, tone: "warn" },
              ]
            : []
        }
        space={source ? t.nothing : undefined}
        left={
          <button
            type="button"
            disabled={off}
            onClick={() => {
              if (!source) return;
              setHandoff({ source, languages: gone.map((l) => l.name), leaveOut: paths, bytes });
              p.build();
            }}
          >
            {t.useInBuild}
          </button>
        }
        reason={reason}
        primary={
          <button
            type="button"
            className="primary"
            disabled={off}
            onClick={() => {
              const ok = queueEdits(paths.map((path) => ({ op: "delete", path })));
              setRefused(!ok);
              if (ok) p.open("edit");
            }}
          >
            {t.sendToEdit}
          </button>
        }
      />
    </>
  );
}
