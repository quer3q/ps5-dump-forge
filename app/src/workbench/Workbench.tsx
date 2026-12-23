// Workbench: the hub of tools that share one picked game. Edit files loads that game and stays mounted.

import { useCallback, useEffect, useRef, useState, type ComponentType } from "react";

import { pickSource, SourceCard } from "../common";
import { Edit } from "../Edit";
import { useMessages } from "../i18n";
import { Dlc } from "./Dlc";
import { Icon } from "../icons";
import type { Action, Job } from "../jobs";
import { Check } from "./Check";
import { Compare } from "./Compare";
import { Languages } from "./Languages";
import { Metadata } from "./Metadata";
import { MakePatch, makePatchRefusal } from "./MakePatch";
import { Patch } from "./Patch";
import { noteJobs } from "./store";
import { TOOL, ToolEmpty, ToolHeader, type Game, type ToolId, type ToolProps } from "./parts";

type Other = Exclude<ToolId, "edit">;
/** Every tool but Edit files (mounted below, it loads the game): a tool's component goes here. */
const VIEW: Record<Other, ComponentType<ToolProps>> = { check: Check, compare: Compare, languages: Languages, metadata: Metadata, dlc: Dlc, patch: Patch, makepatch: MakePatch };
const OTHERS = (Object.keys(TOOL) as ToolId[]).filter((id): id is Other => id !== "edit");
const GROUPS = ["check", "change", "package"] as const;
const NO_GAME: Game = { source: null, ins: null, error: null, password: null, pending: [] };

export function Workbench(props: {
  outputDirs: string[];
  visible: boolean;
  /** A tool to show, on the game at `path` if given; each new `id` opens it once. */
  open?: { id: number; tool: ToolId; path?: string } | null;
  /** Opens Build on a game (Languages' "Use in Build"); `folder`: not an image or an archive. */
  onBuild?: (path: string, folder: boolean) => void;
  jobs: Job[];
  dispatch: (a: Action) => void;
}) {
  const messages = useMessages();
  const t = messages.workbench;
  const [tool, setTool] = useState<ToolId | null>(null);
  const [game, setGame] = useState(NO_GAME);

  // Edit reads a selection once per id: the picks made here count down, clear of App's.
  const [sel, setSel] = useState<{ id: number; path: string } | null>(null);
  const own = useRef(0);
  const load = useCallback((path: string) => setSel({ id: --own.current, path }), []);
  const pick = useCallback(() => void pickSource(load), [load]);
  const back = useCallback(() => setTool(null), []);
  const makePatch = useCallback(() => setTool("makepatch"), []);
  // A hand-off with a game shows its tool once Edit took the game: declined, the tool on screen stays with its game.
  const asked = useRef(props.open);
  useEffect(() => {
    const o = props.open;
    if (!o) return;
    asked.current = o;
    if (o.path) setSel({ id: o.id, path: o.path });
    else setTool(o.tool);
  }, [props.open]);
  // Held by an Apply: Edit files says so.
  const onPicked = useCallback((id: number, held: boolean) => {
    if (asked.current?.id === id) setTool(held ? "edit" : asked.current.tool);
  }, []);
  useEffect(() => noteJobs(props.jobs), [props.jobs]);

  // A tool opens with its name focused; back at the hub, the tile that opened it.
  const tile = useRef<HTMLElement | null>(null);
  const shown = useRef(tool);
  useEffect(() => {
    if (shown.current === tool) return;
    shown.current = tool;
    if (tool) document.getElementById(`wb-head-${tool}`)?.focus();
    else if (tile.current?.isConnected) tile.current.focus();
  }, [tool]);

  // Escape leaves a tool, unless a dialog, a menu or a field has its own use for it.
  useEffect(() => {
    if (!props.visible || !tool) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || e.defaultPrevented || document.querySelector('[aria-modal="true"]')) return;
      if (e.target instanceof Element && e.target.closest("input, textarea, select, details, [role=menu]")) return;
      e.preventDefault(); // Android's Back is an Escape: handled here, so the app stays open
      setTool(null);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [props.visible, tool]);

  const has = game.source !== null;
  const openTile = (id: ToolId) => ({
    "aria-disabled": !has || undefined,
    "aria-describedby": has ? undefined : "wb-pick-first",
    onClick: (e: { currentTarget: HTMLElement }) => {
      if (!has) return;
      tile.current = e.currentTarget;
      setTool(id);
    },
  });
  const toolProps = (id: ToolId): ToolProps => ({
    source: game.source,
    ins: game.ins,
    password: game.password,
    pending: game.pending,
    visible: props.visible && tool === id,
    pick,
    back,
    open: setTool,
    build: () => game.source && props.onBuild?.(game.source, (game.ins?.kind ?? "folder") === "folder"),
    jobs: props.jobs,
    dispatch: props.dispatch,
  });

  return (
    <>
      <div className="screen" hidden={tool !== null}>
        {game.source ? (
          <SourceCard
            path={game.source}
            onPick={load}
            busy={!game.ins && !game.error}
            error={game.error}
            ins={game.ins}
            prefix="w"
            onUnlock={() => game.source && load(game.source)}
          />
        ) : (
          <ToolEmpty onPick={pick} note={t.pickText} />
        )}
        <section className="card tool-primary" aria-labelledby="wb-t-edit">
          <span className="head-icon">
            <Icon name="pencil" />
          </span>
          <div className="grow">
            <h2 id="wb-t-edit">{t.tools.edit.name}</h2>
            <p className="muted">{t.tools.edit.line}</p>
          </div>
          <button type="button" className="primary" {...openTile("edit")}>
            {t.open}
          </button>
        </section>
        <section className="card" aria-label={t.more}>
          {!has && (
            <p className="note-line pick-first" id="wb-pick-first">
              <Icon name="info" />
              <span>{t.pickFirst}</span>
            </p>
          )}
          <div className="tool-groups">
            {GROUPS.map((g) => (
              <div className="tool-group" key={g}>
                <h3>{t.groups[g]}</h3>
                <ul>
                  {OTHERS.filter((id) => TOOL[id].group === g).map((id) => (
                    <li key={id}>
                      <button type="button" className="tool" {...openTile(id)}>
                        <Icon name={TOOL[id].icon} />
                        <span className="tool-name">
                          {t.tools[id].name}
                          {id === "makepatch" && makePatchRefusal(game.source, game.ins) === "notPkg" && <span className="tag">{t.needsPkg}</span>}
                        </span>
                        <span className="tool-line">{t.tools[id].line}</span>
                        <span className="chev">
                          <Icon name="chevron" />
                        </span>
                      </button>
                    </li>
                  ))}
                </ul>
              </div>
            ))}
          </div>
        </section>
      </div>
      <div className="screen" hidden={tool !== "edit"}>
        <ToolHeader tool="edit" ins={game.ins} source={game.source} onBack={back} onPick={pick} />
        <Edit
          outputDirs={props.outputDirs}
          visible={props.visible && tool === "edit"}
          selection={sel}
          jobs={props.jobs}
          dispatch={props.dispatch}
          onLoaded={setGame}
          pick={pick}
          onMakePatch={makePatch}
          onPicked={onPicked}
        />
      </div>
      {OTHERS.map((id) => {
        const Tool = VIEW[id];
        return (
          <div className={TOOL[id].buildChips ? "screen build" : "screen"} key={id} hidden={tool !== id}>
            {/* A tool's state is one game's: another game mounts it anew. */}
            <Tool key={game.source} {...toolProps(id)} />
          </div>
        );
      })}
    </>
  );
}
