// The Install screen's queue: packages collected for one approval. Memory only: gone with the page.

import { useSyncExternalStore } from "react";

import type { InstallInfo } from "./InstallDialog";

/** A queued package; `target`: the paired PS5 (key id) it was queued for, else the screen's choice; `error`: why its last install didn't start. */
export interface Queued extends InstallInfo {
  target?: string;
  error?: string;
}

/** `target`: the screen's PS5 (key id) for packages queued without one; unused on the PS5. */
export interface InstallQueue {
  items: Queued[];
  target: string | null;
}

let state: InstallQueue = { items: [], target: null };
const subs = new Set<() => void>();
let opener: (() => void) | null = null;

function set(next: InstallQueue): void {
  state = next;
  subs.forEach((f) => f());
}

const subscribe = (f: () => void) => {
  subs.add(f);
  return () => void subs.delete(f);
};

export const useInstallQueue = (): InstallQueue => useSyncExternalStore(subscribe, () => state);

/** App's: shows the Install screen. */
export const setInstallOpener = (f: (() => void) | null): void => {
  opener = f;
};

/** Adds packages (`target`: the PS5 they go to): one already queued keeps its place, its facts renewed and its error cleared. */
export function addInstall(items: InstallInfo[], target?: string): void {
  const byPath = new Map(state.items.map((i) => [i.path, i]));
  // shortcut: one entry per path, so queuing it for a second PS5 moves it there.
  for (const i of items) byPath.set(i.path, { ...byPath.get(i.path), ...i, target, error: undefined });
  set({ ...state, items: [...byPath.values()] });
}

/** Adds packages from another screen, then shows the Install screen. */
export function queueInstall(items: InstallInfo[], target?: string): void {
  addInstall(items, target);
  opener?.();
}

export const removeInstall = (paths: string[]): void =>
  set({ ...state, items: state.items.filter((i) => !paths.includes(i.path)) });

export const failInstall = (path: string, error: string): void =>
  set({ ...state, items: state.items.map((i) => (i.path === path ? { ...i, error } : i)) });

export const setInstallTarget = (target: string | null): void => set({ ...state, target });
