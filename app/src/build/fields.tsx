// Build's own setting fields: target.tsx's without their notes (explanations in tooltips only).

import { useId, useLayoutEffect, useRef, useState, type CSSProperties, type RefObject } from "react";
import type { InnerFormat, KrakenLevel } from "../api";
import { basename, FormatPicker, PathLine } from "../common";
import { pick } from "../api";
import { useMessages } from "../i18n";
import { setPrefs } from "../prefs";
import { Icon, type IconName } from "../icons";
import { type Engine, type PackLevel } from "./formats";

const PACK_LEVELS: PackLevel[] = ["fast", "medium", "max"];
const PACK_ICON: Record<PackLevel, IconName> = { fast: "bolt", medium: "scale", max: "compress" };
const KRAKEN_LEVELS: KrakenLevel[] = ["fast", "balanced", "smallest", "stored"];
const KRAKEN_ICON: Record<KrakenLevel, IconName> = { fast: "bolt", balanced: "scale", smallest: "compress", stored: "file" };
const INNER_FORMATS: InnerFormat[] = ["exfat", "ffpkg", "ffpfs"];

/** A level's tone by package size: smallest green, the middle teal, quickest amber, stored gray. */
const TONE: Record<PackLevel | KrakenLevel, string> = {
  fast: "lv-amber",
  medium: "lv-teal",
  balanced: "lv-teal",
  max: "lv-green",
  smallest: "lv-green",
  stored: "lv-gray",
};
const ZLIB_TONE = (n: number) => (n === 0 ? "lv-gray" : n <= 3 ? "lv-amber" : n <= 6 ? "lv-teal" : "lv-green");

/** The callout's bubble: `x` is the anchor's centre from the row's left edge (null: no arrow, the anchor isn't on the
 *  row right above it); the arrow points at it, the bubble stays inside the row. */
function useCallout(row: RefObject<HTMLElement | null>, bubble: RefObject<HTMLElement | null>, x: () => number | null, deps: unknown[]) {
  useLayoutEffect(() => {
    const place = () => {
      const r = row.current, b = bubble.current;
      if (!r || !b) return;
      const at = x();
      b.classList.toggle("no-arrow", at === null);
      b.style.maxWidth = `${r.clientWidth}px`;
      const left = at === null ? 0 : Math.max(0, Math.min(at - b.offsetWidth / 2, r.clientWidth - b.offsetWidth));
      b.style.marginLeft = `${left}px`;
      if (at !== null) b.style.setProperty("--ax", `${Math.max(14, Math.min(at - left, b.offsetWidth - 14))}px`);
    };
    place();
    const ro = new ResizeObserver(place);
    ro.observe(row.current!);
    if (bubble.current) ro.observe(bubble.current);
    return () => ro.disconnect();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, deps);
}

/** A labelled row of level chips (one pressed) and a callout with the shown level's hint. */
function LevelRow<T extends PackLevel | KrakenLevel>(props: {
  label: string;
  groupLabel: string;
  options: T[];
  value: T;
  onChange: (v: T) => void;
  icon: (v: T) => IconName;
  text: (v: T) => string;
  hint: (v: T) => string;
}) {
  const id = useId();
  const [focus, setFocus] = useState<T | null>(null);
  const row = useRef<HTMLDivElement>(null);
  const bubble = useRef<HTMLSpanElement>(null);
  const chips = useRef<(HTMLButtonElement | null)[]>([]);
  const shown = focus ?? props.value;
  useCallout(
    row,
    bubble,
    () => {
      const c = chips.current[props.options.indexOf(shown)];
      const last = chips.current[chips.current.length - 1];
      // Chips wrapped onto more rows: an arrow from under the last row would point at the wrong chip.
      if (!c || (last && c.offsetTop < last.offsetTop)) return null;
      return c.offsetLeft + c.offsetWidth / 2;
    },
    [shown, props.hint(shown)],
  );
  return (
    <div className="b-field b-lvrow" ref={row}>
      <span className="label" aria-hidden="true">
        {props.label}
      </span>
      <div className="b-chips" role="group" aria-label={props.groupLabel}>
        {props.options.map((v, i) => (
          <button
            key={v}
            ref={(el) => {
              chips.current[i] = el;
            }}
            type="button"
            className={`b-chip b-lv ${TONE[v]}`}
            aria-pressed={props.value === v}
            aria-describedby={id}
            onClick={() => props.onChange(v)}
            onFocus={() => setFocus(v)}
            onBlur={() => setFocus(null)}
          >
            <Icon name={props.icon(v)} />
            {props.text(v)}
          </button>
        ))}
      </div>
      <span id={id} ref={bubble} className={`b-callout ${TONE[shown]}`} aria-live="polite">
        {props.hint(shown)}
      </span>
    </div>
  );
}

/** zstd / LZ4 Pack's Fast / Medium / Max. */
export function PackLevelField(props: { engine: Engine; value: PackLevel; onChange: (l: PackLevel) => void }) {
  const p = useMessages().pack;
  const t = useMessages().target;
  return (
    <LevelRow
      label={t.compression}
      groupLabel={t.compressionLevel}
      options={PACK_LEVELS}
      value={props.value}
      onChange={props.onChange}
      icon={(l) => PACK_ICON[l]}
      text={(l) => p.levels[l]}
      hint={(l) => p.levelNotes[props.engine][l].text}
    />
  );
}

/** fpkg: Fast / Balanced / Smallest / Stored. */
export function KrakenLevelField(props: { value: KrakenLevel; onChange: (l: KrakenLevel) => void; ps4?: boolean }) {
  const t = useMessages().target;
  const notes = props.ps4 ? t.ps4Kraken : t.kraken;
  return (
    <LevelRow
      label={t.compression}
      groupLabel={t.compressionLevel}
      options={KRAKEN_LEVELS}
      value={props.value}
      onChange={(l) => (setPrefs({ krakenLevel: l }), props.onChange(l))}
      icon={(l) => KRAKEN_ICON[l]}
      text={(l) => t.kraken[l].label}
      hint={(l) => notes[l].note.text}
    />
  );
}

/** ffpfsc: the zlib level slider, tinted by zone, its hint in a callout under the thumb. */
export function ZlibLevelField(props: { value: number; onChange: (n: number) => void }) {
  const t = useMessages().target;
  const id = useId();
  const row = useRef<HTMLDivElement>(null);
  const bubble = useRef<HTMLSpanElement>(null);
  const input = useRef<HTMLInputElement>(null);
  const thumb = 22; // the webkit thumb's width: keep equal to the `.b-zl` thumb rule in build.css
  const f = props.value / 9;
  const hint = t.zlibHint(props.value);
  useCallout(
    row,
    bubble,
    () => {
      const i = input.current!, rtl = getComputedStyle(i).direction === "rtl";
      return i.offsetLeft + thumb / 2 + (rtl ? 1 - f : f) * (i.offsetWidth - thumb);
    },
    [props.value, hint],
  );
  return (
    <div className={`field inner b-zl ${ZLIB_TONE(props.value)}`} ref={row}>
      <label className="label range-label" htmlFor={`${id}-r`}>
        <span>{t.compressionLevel}</span>
        <span className="range-value" aria-hidden="true">
          {props.value}
        </span>
      </label>
      <input
        id={`${id}-r`}
        ref={input}
        type="range"
        className="range"
        min={0}
        max={9}
        step={1}
        value={props.value}
        style={{ "--pct": `calc(${thumb / 2}px + ${f} * (100% - ${thumb}px))` } as CSSProperties}
        aria-describedby={id}
        onChange={(e) => props.onChange(Number(e.target.value))}
      />
      <span id={id} ref={bubble} className="b-callout" aria-live="polite">
        {hint}
      </span>
    </div>
  );
}

/** ffpfsc: the image inside. */
export function InnerField(props: { value: InnerFormat; onChange: (f: InnerFormat) => void }) {
  const t = useMessages().target;
  return (
    <div className="field inner">
      <span className="label" aria-hidden="true">
        {t.imageInside}
      </span>
      <FormatPicker
        name="b-inner-format"
        label={t.imageInsideLabel}
        className="inner"
        formats={INNER_FORMATS}
        value={props.value}
        onChange={props.onChange}
      />
    </div>
  );
}

export function Toggle(props: {
  label: string;
  checked: boolean;
  onChange: (on: boolean) => void;
  disabled?: boolean;
  tip?: string;
  className?: string;
}) {
  const id = useId();
  const why = props.disabled ? props.tip : undefined;
  return (
    <div className={`field verify ${props.className ?? ""}`} title={props.tip}>
      <label className="switch">
        <input
          type="checkbox"
          className="visually-hidden"
          checked={props.checked}
          disabled={props.disabled}
          aria-describedby={why ? id : undefined}
          onChange={(e) => props.onChange(e.target.checked)}
        />
        <span className="switch-track" aria-hidden="true" />
        <span>{props.label}</span>
      </label>
      {why && (
        <p className="muted b-why" id={id}>
          {why}
        </p>
      )}
    </div>
  );
}

/** Pack's custom rules: a TOML file on any device, Pick and Clear. */
export function RulesPick(props: { value: string | null; onChange: (p: string | null) => void }) {
  const t = useMessages().pack.rules;
  const c = useMessages().common;
  const choose = async () => {
    const p = await pick({ directory: false, title: t.pickTitle, extensions: ["toml"], nasExtensions: ["toml"], nas: true, devices: true });
    if (p !== null) props.onChange(p);
  };
  return (
    <div className="field inner" title={`${t.info} ${t.warn}`}>
      <span className="label">{props.value === null ? t.title : t.titleWith(basename(props.value) || props.value)}</span>
      {props.value !== null && <PathLine path={props.value} />}
      <div className="row">
        <button type="button" className="small" onClick={() => void choose()}>
          <Icon name="file" />
          {c.pickButton}
        </button>
        {props.value !== null && (
          <button type="button" className="small" onClick={() => props.onChange(null)}>
            {t.clear}
          </button>
        )}
      </div>
    </div>
  );
}
