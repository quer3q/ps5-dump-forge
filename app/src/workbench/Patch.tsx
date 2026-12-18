// Apply patch: a patch .pkg and its base .pkg built into the updated game, as a Build job.

import { useEffect, useRef, useState } from "react";

import { api, errorText, pick, type Format, type Inspection, type KrakenLevel } from "../api";
import { BChip, formatIcon } from "../build/packs";
import { KrakenLevelField } from "../build/fields";
import { size, TARGETS } from "../build/formats";
import type { SummaryLine } from "../build/steps";
import { dirname, isNetwork, kindLabel, useFreeSpace, useKrakenLevel, usePeerPath } from "../common";
import { gameTitle, useMessages } from "../i18n";
import { Icon } from "../icons";
import { getPrefs } from "../prefs";
import { useOutput } from "../target";
import { ClosingCard, readRequest, ToolEmpty, ToolHeader, useToolJob, type ToolProps } from "./parts";

const titleOf = (ins: Inspection) => gameTitle(ins.title_names, ins.title_name) ?? ins.title_id ?? "";

export function Patch(p: ToolProps) {
  const messages = useMessages();
  const t = messages.wbPatch;
  const bm = messages.build;
  const shown = usePeerPath();
  const { source, ins } = p;
  const isPatch = !!source && !!ins?.patch;
  const ps4 = ins?.ps4_kind === "patch";

  const [base, setBase] = useState<{ path: string; ins: Inspection | null } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [format, setFormat] = useState<Format>("pkg");
  const [level, setLevel] = useState<KrakenLevel | null>(null);
  const picked = useRef<string | null>(null);
  const run = useToolJob(p.dispatch, () => {});
  const out = useOutput(format, p.jobs, setError, null, p.visible);

  // A new patch: its base and name start over.
  useEffect(() => {
    picked.current = null;
    setBase(null);
    setError(null);
    if (isPatch) out.reset(source, format);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [source, isPatch]);
  const named = useRef(format);
  useEffect(() => {
    if (named.current === format) return;
    named.current = format;
    if (isPatch) out.retarget(source, format);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [format]);

  const free = useFreeSpace(p.visible && isPatch ? out.dir : "");
  const level0 = useKrakenLevel(level);
  const header = <ToolHeader tool="patch" ins={ins} source={source} onBack={p.back} onPick={p.pick} />;
  if (!isPatch)
    return (
      <>
        {header}
        <ToolEmpty onPick={p.pick} text={messages.workbench.tools.patch.empty} tool="patch" />
      </>
    );

  const chooseBase = async () => {
    const path = await pick({ directory: false, title: ps4 ? t.ps4PickTitle : t.pickTitle, extensions: ["pkg"], start: dirname(source) });
    if (path === null) return;
    picked.current = path;
    setError(null);
    setBase({ path, ins: null });
    try {
      const got = await api.inspect(path);
      if (picked.current === path) setBase({ path, ins: got });
    } catch (e) {
      // An older pick's late answer: dropped.
      if (picked.current !== path) return;
      setBase(null);
      setError(errorText(e));
    }
  };

  const b = base?.ins ?? null;
  const refusal = !base
    ? undefined
    : isNetwork(base.path)
      ? t.onDevice
      : ps4 && b && b.ps4_kind !== "game"
        ? t.notPs4Game
        : ps4 && b && b.title_id !== ins.title_id
          ? t.otherGame(b.title_id ?? "", ins.title_id ?? "")
          : b?.patch
            ? t.isPatch
        : !ps4 && b && (!b.content_id || b.content_id !== ins.content_id)
          ? b.content_id
            ? t.otherGame(b.content_id, ins.content_id ?? "")
            : t.noContentId
          : undefined;
  const reason = refusal ?? (!base || !b ? t.pickFirst : out.target ? undefined : t.outputPending);
  const title = titleOf(ins);
  const lines: SummaryLine[] = [{ text: t.sumBuilds(title, ins.version ?? "") }, { text: out.target && out.name ? bm.output(out.name, shown(out.dir)) : bm.naming }];
  const apply = () =>
    run.start(
      readRequest(source, p.password, {
        format,
        output: out.target,
        patch_base: base!.path,
        inner: format === "ffpfsc" ? "exfat" : null,
        replace_ampr_emu: getPrefs().replaceAmprEmu,
        ...(format === "pkg" && !ps4 && { kraken_level: level ?? getPrefs().krakenLevel }),
      }),
    );
  return (
    <>
      {header}
      <section className="card build" aria-labelledby="wb-patch-h">
        <div className="card-head">
          <h2 id="wb-patch-h">{t.heading}</h2>
        </div>
        <p className="note-line muted">
          <Icon name="info" />
          <span>{ps4 ? t.ps4Lead : t.lead}</span>
        </p>
        <div className="field">
          <div className="row">
            <span className="out-box path grow">{base ? shown(base.path) : <span className="muted">{t.pick}</span>}</span>
            <button type="button" className="small" onClick={() => void chooseBase()}>
              <Icon name="folder" />
              {base ? t.changeBase : messages.common.pickButton}
            </button>
          </div>
          {b && <p className="muted">{t.baseLine(titleOf(b), b.content_id ?? "", b.version ?? "")}</p>}
          {refusal && (
            <p className="note-line block" role="alert">
              <Icon name="alert" />
              <span>{refusal}</span>
            </p>
          )}
          {error && <p className="bad backend" role="alert">{error}</p>}
        </div>
        <div className="field b-field">
          <span className="label" id="wb-patch-fmt">{t.target}</span>
          <div className="b-chips" role="group" aria-labelledby="wb-patch-fmt">
            {TARGETS.map((f) => (
              <BChip key={f} pressed={format === f} title={bm.cards[f]} best={f === "pkg"} onClick={() => setFormat(f)}>
                <Icon name={formatIcon(f)} />
                {kindLabel(f)}
              </BChip>
            ))}
          </div>
        </div>
        {format === "pkg" && !ps4 && (
          <div className="field">
            <KrakenLevelField value={level0} onChange={setLevel} />
          </div>
        )}
        <div className="field">
          <span className="label">{t.output}</span>
          <div className="row">
            <span className="out-box path grow">{out.target ? shown(out.target) : <span className="muted">{t.outputPending}</span>}</span>
            <button type="button" className="small" onClick={() => void out.choose(source)}>
              <Icon name="folder" />
              {messages.common.pickButton}
            </button>
          </div>
        </div>
      </section>
      <ClosingCard
        lines={lines}
        space={t.space(free === null ? null : size(free), shown(out.dir))}
        reason={reason}
        run={{ ...run, label: t.running, failed: t.failed }}
        primary={
          <button type="button" className="primary" disabled={!!reason} onClick={() => void apply()}>
            <Icon name="package" />
            {t.go}
          </button>
        }
      />
    </>
  );
}
