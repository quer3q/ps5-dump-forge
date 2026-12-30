// Make patch: a changes folder against the Workbench game's base .pkg, built into an update package.

import { useEffect, useState } from "react";

import { api, pick, type Inspection, type KrakenLevel } from "../api";
import { KrakenLevelField } from "../build/fields";
import { size } from "../build/formats";
import type { SummaryLine } from "../build/steps";
import { basename, dirname, isNetwork, joinPath, useFreeSpace, useKrakenLevel, usePeerPath } from "../common";
import { gameTitle, useMessages } from "../i18n";
import { Icon } from "../icons";
import { patchName } from "../naming";
import { running } from "../target";
import { ClosingCard, readRequest, ToolEmpty, ToolHeader, useToolJob, type ToolProps } from "./parts";

// The wbMakePatch key refusing a base, undefined when it can be patched.
export function makePatchRefusal(source: string | null, ins: Inspection | null): "onDevice" | "notPkg" | "isPatch" | "isDlc" | "isPs4" | undefined {
  if (!source) return undefined;
  if (isNetwork(source)) return "onDevice";
  if (!/\.pkg$/i.test(source)) return "notPkg";
  if (ins?.patch) return "isPatch";
  if (ins?.additional_content) return "isDlc";
  if (ins?.ps4_kind) return "isPs4";
  return undefined;
}

export function MakePatch(p: ToolProps) {
  const messages = useMessages();
  const t = messages.wbMakePatch;
  const bm = messages.build;
  const shown = usePeerPath();
  const { source, ins } = p;
  const [changes, setChanges] = useState<{ base: string; path: string } | null>(null);
  const [dirPicked, setDirPicked] = useState<{ base: string; dir: string } | null>(null);
  const [level, setLevel] = useState<KrakenLevel | null>(null);
  const run = useToolJob(p.dispatch, () => {});
  const level0 = useKrakenLevel(level);

  const key = makePatchRefusal(source, ins);
  const refusal = key && t[key];
  const ok = !!source && !refusal;
  // The output's folder: beside the base unless one was picked for this base.
  const dir = ok ? (dirPicked?.base === source ? dirPicked.dir : dirname(source)) : "";
  // Names in use there: the folder's files (listed again as jobs start and end) and unfinished jobs' outputs.
  const busy = running(p.jobs).join("\n");
  const [listed, setListed] = useState<{ dir: string; names: string[] } | null>(null);
  useEffect(() => {
    if (!dir || !p.visible) return;
    let gone = false;
    api.listDir(dir).then(
      (l) => !gone && setListed({ dir, names: l.entries.map((e) => e.name) }),
      () => {}, // core refuses a taken name anyway
    );
    return () => {
      gone = true;
    };
  }, [dir, p.visible, busy]);
  const taken = [
    ...(listed?.dir === dir ? listed.names : []),
    ...running(p.jobs).filter((o) => dirname(o) === dir).map(basename),
  ];
  const target = ok ? joinPath(dir, patchName(basename(source).replace(/\.pkg$/i, ""), new Set(taken.map((n) => n.toLowerCase())))) : "";
  const free = useFreeSpace(p.visible ? dir : "");
  const header = <ToolHeader tool="makepatch" ins={ins} source={source} onBack={p.back} onPick={p.pick} />;
  if (!source)
    return (
      <>
        {header}
        <ToolEmpty onPick={p.pick} text={messages.workbench.tools.makepatch.empty} tool="makepatch" />
      </>
    );
  if (refusal)
    return (
      <>
        {header}
        <section className="card" aria-label={messages.workbench.tools.makepatch.name}>
          <p className="note-line block" role="alert">
            <Icon name="alert" />
            <span>{refusal}</span>
          </p>
          <div className="row end">
            <button type="button" className="primary" onClick={p.pick}>
              <Icon name="folder" />
              {messages.workbench.pickGame}
            </button>
          </div>
        </section>
      </>
    );

  const chooseChanges = async () => {
    const path = await pick({ directory: true, title: t.pickTitle, start: dirname(source) });
    if (path === null) return;
    setChanges({ base: source, path });
  };
  const chooseDir = async () => {
    const d = await pick({ directory: true, title: t.pickOutput, start: dir });
    if (d !== null) setDirPicked({ base: source, dir: d });
  };
  const changesDir = changes?.base === source ? changes.path : null;
  const reason = changesDir ? undefined : t.pickFirst;
  const title = (ins && (gameTitle(ins.title_names, ins.title_name) ?? ins.title_id)) || basename(source);
  const lines: SummaryLine[] = [
    { text: t.sumBase(title, ins?.version ?? "") },
    { text: t.sumVersion(ins?.version ?? "") },
    { text: bm.output(basename(target), shown(dir)) },
  ];
  const make = () =>
    run.start(readRequest(changesDir!, null, { format: "pkg", output: target, patch_base: source, kraken_level: level0 }));
  return (
    <>
      {header}
      <section className="card build" aria-labelledby="wb-mp-h">
        <div className="card-head">
          <h2 id="wb-mp-h">{t.heading}</h2>
        </div>
        <p className="note-line muted">
          <Icon name="info" />
          <span>{t.lead}</span>
        </p>
        <div className="field">
          <div className="row">
            <span className="out-box path grow">{changesDir ? shown(changesDir) : <span className="muted">{t.pick}</span>}</span>
            <button type="button" className="small" onClick={() => void chooseChanges()}>
              <Icon name="folder" />
              {changesDir ? t.change : messages.common.pickButton}
            </button>
          </div>
        </div>
        <div className="field b-scope">
          <KrakenLevelField value={level0} onChange={setLevel} />
        </div>
        <div className="field">
          <span className="label">{t.output}</span>
          <div className="row">
            <span className="out-box path grow">{shown(target)}</span>
            <button type="button" className="small" onClick={() => void chooseDir()}>
              <Icon name="folder" />
              {messages.common.pickButton}
            </button>
          </div>
        </div>
      </section>
      <ClosingCard
        lines={lines}
        space={t.space(free === null ? null : size(free), shown(dir))}
        reason={reason}
        run={{ ...run, label: t.running, failed: t.failed }}
        primary={
          <button type="button" className="primary" disabled={!!reason} onClick={make}>
            <Icon name="package" />
            {t.go}
          </button>
        }
      />
    </>
  );
}
