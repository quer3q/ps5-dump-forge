// What the Workbench tools and Build share about the picked game. Memory only: gone with the page.

import { useSyncExternalStore } from "react";

import type { DumpCheck, Edit, JobId } from "../api";
import type { Job } from "../jobs";

function store<T>(value: T) {
  const subs = new Set<() => void>();
  return {
    get: () => value,
    set(next: T) {
      value = next;
      subs.forEach((f) => f());
    },
    subscribe(f: () => void) {
      subs.add(f);
      return () => void subs.delete(f);
    },
  };
}

/** Languages' "Use in Build": the files Build leaves out of `source`. */
export interface Handoff {
  source: string;
  languages: string[];
  leaveOut: string[];
  bytes: number;
}
const handoff = store<Handoff | null>(null);
export const setHandoff = (h: Handoff | null): void => handoff.set(h);
export const useHandoff = (): Handoff | null => useSyncExternalStore(handoff.subscribe, handoff.get);

/** How many jobs that write a source have ended, by its path: what was read before the last one is out of date. */
const revisions = store<Record<string, number>>({});
const counted = new Set<JobId>();
/** Counts each ended edit job (a rebuild too) and metadata restore once. */
export function noteJobs(jobs: Job[]): void {
  let next = revisions.get();
  for (const j of jobs) {
    const r = j.request;
    if (!j.result || !r || counted.has(j.id)) continue;
    counted.add(j.id);
    if (r.edits?.length || (r.recover_metadata && !r.recover_metadata.preview)) next = { ...next, [r.source]: (next[r.source] ?? 0) + 1 };
  }
  if (next !== revisions.get()) revisions.set(next);
}
export const useRevision = (source: string | null): number =>
  useSyncExternalStore(revisions.subscribe, () => (source === null ? 0 : (revisions.get()[source] ?? 0)));

/** The last Dump check: when it ended, how many edits were pending then, the source's revision then. */
export interface Checked {
  source: string;
  check: DumpCheck;
  at: number;
  pending: number;
  revision: number;
  /** A job has written the source since. */
  stale: boolean;
}
const checked = store<Omit<Checked, "stale"> | null>(null);
export const setCheck = (source: string, check: DumpCheck, at: number, pending: number): void =>
  checked.set({ source, check, at, pending, revision: revisions.get()[source] ?? 0 });
export function useCheck(source: string | null): Checked | null {
  const c = useSyncExternalStore(checked.subscribe, checked.get);
  const revision = useRevision(source);
  return c && c.source === source ? { ...c, stale: c.revision !== revision } : null;
}

/** This device's jobs at every progress event (App feeds them): a tool follows its one job here, the screens keep the settled list. */
const live = store<Job[]>([]);
export const setLiveJobs = (jobs: Job[]): void => live.set(jobs);
export const useLiveJob = (id: JobId | null): Job | undefined =>
  useSyncExternalStore(live.subscribe, () => (id === null ? undefined : live.get().find((j) => j.id === id)));

let taker: ((edits: Edit[]) => boolean) | null = null;
/** Edit files, the one taker of `queueEdits`. */
export function onQueuedEdits(f: (edits: Edit[]) => boolean): () => void {
  taker = f;
  return () => {
    if (taker === f) taker = null;
  };
}
/** Adds `edits` to Edit files' pending changes as one batch; false when it can't take them now (nothing is added). */
export const queueEdits = (edits: Edit[]): boolean => taker?.(edits) ?? false;
