// Whether this device's queue is held (core's `Jobs::held`): memory only, set by the Queue's button
// and, in the http build, by every poll of `GET /api/jobs` so other viewers and a reload follow.

import { useSyncExternalStore } from "react";
import type { Job } from "./jobs";

let held = false;
const watchers = new Set<() => void>();

export function setQueueHeld(next: boolean): void {
  if (next === held) return;
  held = next;
  watchers.forEach((w) => w());
}

/** A not-yet-started job of this device while the queue is held (the one predicate Queue, JobList and App read). */
export const isHeldJob = (held: boolean, j: Job): boolean => held && j.stage === undefined && !j.remote;

export function getQueueHeld(): boolean {
  return held;
}

export function useQueueHeld(): boolean {
  return useSyncExternalStore(
    (w) => (watchers.add(w), () => void watchers.delete(w)),
    () => held,
  );
}
