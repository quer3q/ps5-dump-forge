// The Install screen: packages collected from the File explorer, Transfer and Connect,
// installed after one approval (here on the PS5, else on a paired online PS5 over FLINK).

import { useEffect, useRef, useState } from "react";

import { api, connect, errorText, pickFiles, prettyBytes, runtimePlatform, type PackageContent, type PackagePlatform, type RuntimePlatform } from "./api";
import { CardHead, PathLine } from "./common";
import { connectError } from "./Connect";
import { useMessages } from "./i18n";
import { Icon } from "./icons";
import { confirmInstall, installRequest, packageLabel } from "./InstallDialog";
import { addInstall, failInstall, removeInstall, setInstallTarget, useInstallQueue, type Queued } from "./installQueue";
import type { Action } from "./jobs";
import { CopyStatus, type StatusLine } from "./Transfer";
import { refreshConnect, useConnectState } from "./useConnectState";

const TONE: Record<PackageContent, string> = { game: "", patch: " orange", additional_content: " violet", unknown: "" };
const PLATFORM: Record<PackagePlatform, string | null> = { ps4: "PS4", ps5: "PS5", unknown: null };


export function Install(props: { dispatch: (a: Action) => void; onQueue: () => void; onConnect: () => void }) {
  const m = useMessages();
  const t = m.install;
  const { items, target } = useInstallQueue();
  const snap = useConnectState();
  const [platform, setPlatform] = useState<RuntimePlatform | null>(null);
  const [busy, setBusy] = useState(false);
  const [line, setLine] = useState<StatusLine | null>(null);
  const guard = useRef(false);
  useEffect(() => void runtimePlatform().then(setPlatform, () => {}), []);

  const here = platform === "ps5";
  const ps5s = (snap.state?.devices ?? []).filter((d) => d.platform === "ps5");
  const peers = ps5s.filter((d) => d.online);
  // A chosen PS5 that is offline stops the install: never fall back to another console. One that was forgotten
  // falls back to an online one; the single confirm dialog names the console before anything starts.
  const chosen = ps5s.find((d) => d.key_id === target);
  const peer = here ? null : chosen ? (chosen.online ? chosen : null) : (peers[0] ?? null);
  // Where a package goes: the PS5 it was queued for (Connect, Transfer), else here on the PS5 (null), else `peer`.
  const keyOf = (i: Queued): string | null | undefined => i.target ?? (here ? null : peer?.key_id);
  const nameOf = (key: string) => ps5s.find((d) => d.key_id === key)?.name ?? key;
  const ready = (i: Queued) => (i.target ? !!ps5s.find((d) => d.key_id === i.target)?.online : here || !!peer);
  // Only packages queued without a PS5 need the screen's choice.
  const loose = items.some((i) => !i.target);
  const firstTarget = items.find((i) => i.target)?.target;
  const reason =
    platform === null ? null
    : items.length === 0 ? t.needPackages
    : items.some(ready) ? null
    : loose && chosen && peers.length > 0 ? t.offline(chosen.name)
    : !loose && firstTarget ? t.offline(nameOf(firstTarget))
    : t.noPs5;
  const noPs5Note = !here && platform !== null && loose && peers.length === 0;
  const addButton = useRef<HTMLButtonElement>(null);
  // A removed row or Clear takes its focused button away: focus goes to Add packages.
  const drop = (paths: string[]) => {
    removeInstall(paths);
    addButton.current?.focus();
  };

  // One action at a time: the guard stops a second press before the state shows `busy`.
  const run = async (f: () => Promise<void>) => {
    if (guard.current) return;
    guard.current = true;
    setBusy(true);
    try {
      await f();
    } finally {
      guard.current = false;
      setBusy(false);
    }
  };

  const add = () =>
    run(async () => {
      setLine(null);
      const paths = await pickFiles({ directory: false, title: t.pickTitle, extensions: ["pkg"] }).catch(() => null);
      // ponytail: a picked file shows its name only; a queued one shows what its sender knew.
      if (paths?.length) addInstall(paths.map((path) => ({ path })));
    });

  const install = () =>
    run(async () => {
      setLine(null);
      const keys = items.map(keyOf);
      // shortcut: devices are told apart by name; two paired PS5s named alike read as one.
      const named = keys.map((k) => (k ? nameOf(k) : undefined));
      const mixed = new Set(named).size > 1;
      const batch = items.map((i, n) => ({ ...i, device: named[n] ?? (mixed ? m.connect.thisDevice : undefined) }));
      if (!(await confirmInstall(batch))) return;
      let started = 0;
      let failed = 0;
      let last = "";
      for (const [n, i] of batch.entries()) {
        const key = keys[n];
        try {
          // No PS5 for it (a computer with none online): never installed here.
          if (key === undefined) throw new Error(t.noPs5);
          // Its own PS5 offline or forgotten: that PS5 refuses it, never another console. A flink:// path of
          // another PS5 is refused too (not on its shared disk); either stays queued with the error.
          if (key !== null) await connect.install(key, i.path);
          else {
            const request = installRequest(i.path);
            const id = await api.startJob(request);
            props.dispatch({ type: "started", id, request });
          }
          // shortcut: the same path queued again meanwhile goes too, it would install twice.
          removeInstall([i.path]);
          started++;
        } catch (e) {
          last = key ? connectError(e) : errorText(e);
          failInstall(i.path, last);
          failed++;
        }
      }
      if (batch.some((i) => i.device)) void refreshConnect();
      const one = mixed ? undefined : batch[0].device;
      setLine(
        // A partial failure is a failure: the started ones are in Queue, the rest stay here with their errors.
        failed === 0
          ? { ok: true, text: t.startedMany(started, one) }
          : { ok: false, lead: t.failedSome(failed), text: last },
      );
    });

  return (
    <div className="screen">
      <section className="card library install-card" aria-labelledby="inst-queue">
        <div className="storage-head">
          <CardHead icon="package" title={t.queued} id="inst-queue" />
          <div className="storage-actions">
            <button type="button" className="small" ref={addButton} aria-disabled={busy || undefined} onClick={() => void add()}>
              <Icon name="plus" />
              {t.add}
            </button>
            {items.length > 0 && (
              <button type="button" className="small" aria-disabled={busy || undefined} onClick={() => !busy && drop(items.map((i) => i.path))}>
                {t.clear}
              </button>
            )}
          </div>
        </div>
        {items.length === 0 ? (
          <div className="empty library-empty">
            <span className="empty-icon">
              <Icon name="package" />
            </span>
            <p className="empty-title">{t.emptyTitle}</p>
            <p className="muted">{t.emptyHint}</p>
          </div>
        ) : (
          <ul className="library-rows">
            {items.map((e) => (
              <Item key={e.path} e={e} locked={busy} onRemove={() => drop([e.path])} />
            ))}
          </ul>
        )}
      </section>

      <section className="card compact install-go" aria-label={t.screen}>
        {!here && platform !== null && loose &&
          (noPs5Note ? (
            <p className="note-line warn">
              <Icon name="warn" />
              {/* The button's reason (always noPs5 here): not shown twice. */}
              <span className="grow" id="inst-reason">
                {t.noPs5}
              </span>
              <button type="button" className="small" onClick={props.onConnect}>
                {t.openConnect}
              </button>
            </p>
          ) : (
            (peers.length > 1 || (chosen && !chosen.online && peers.length > 0)) && (
              <label className="install-target">
                <span className="settings-label">{t.installOn}</span>
                <select value={peer?.key_id ?? chosen?.key_id ?? ""} disabled={busy} onChange={(e) => setInstallTarget(e.target.value)}>
                  {chosen && !chosen.online && (
                    <option value={chosen.key_id} disabled>
                      {chosen.name}
                    </option>
                  )}
                  {peers.map((d) => (
                    <option key={d.key_id} value={d.key_id}>
                      {d.name}
                    </option>
                  ))}
                </select>
              </label>
            )
          ))}
        <div className="row end">
          {reason && !noPs5Note && (
            <span id="inst-reason" className="muted hint grow">
              {reason}
            </span>
          )}
          <button
            type="button"
            className="primary"
            aria-disabled={busy || platform === null || !!reason || undefined}
            aria-describedby={reason ? "inst-reason" : undefined}
            onClick={() => platform !== null && !reason && void install()}
          >
            <Icon name="download" />
            {items.length ? t.installN(items.length) : t.install}
          </button>
        </div>
        <CopyStatus line={line} onQueue={props.onQueue} />
      </section>
    </div>
  );
}

function Item(props: { e: Queued; locked: boolean; onRemove: () => void }) {
  const t = useMessages().install;
  const e = props.e;
  const n = packageLabel(e);
  return (
    <li className="library-row">
      <div className="cover none library-cover" aria-hidden="true">
        <Icon name="package" />
      </div>
      <div className="library-text">
        <div className="library-name">{n}</div>
        <div className="library-sub muted">
          {e.title_id && <span>{e.title_id}</span>}
          {e.version && <span>{e.version}</span>}
          {typeof e.size === "number" && <bdi>{prettyBytes(e.size)}</bdi>}
        </div>
        {e.error && (
          <p className="note-line block" role="alert">
            <Icon name="alert" />
            <span className="backend">{e.error}</span>
          </p>
        )}
      </div>
      <div className="library-kind">
        {e.platform && PLATFORM[e.platform] && <span className="tag blue">{PLATFORM[e.platform]}</span>}
        {e.content && <span className={`tag${TONE[e.content]}`}>{t.content[e.content]}</span>}
      </div>
      <div className="library-path">
        <PathLine path={e.path} />
      </div>
      <span className="library-actions">
        <button
          type="button"
          className="small icon-only"
          aria-disabled={props.locked || undefined}
          aria-label={t.remove(n)}
          title={t.remove(n)}
          onClick={() => !props.locked && props.onRemove()}
        >
          <Icon name="x" />
        </button>
      </span>
    </li>
  );
}
