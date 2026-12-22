// The update toast: checked once per start (update.ts); Later hides it until the app or page closes.

import { useEffect, useState } from "react";

import { api, errorText, events, prettyBytes, runtimePlatform, web, type UpdateProgress } from "./api";
import { useMessages } from "./i18n";
import { Icon } from "./icons";
import { checkUpdate, UPDATE_TIMEOUT } from "./update";

// One check per start, StrictMode's second mount included; any failure is no toast.
let check: Promise<string | null> | null = null;
// The PS5's page reloads into the new version; a desktop app updates and restarts in place;
// elsewhere the download opens in the browser.
let reloads = false;
let installs = false;
function newer(): Promise<string | null> {
  check ??= api
    .updateTarget()
    .then(async (t) => {
      if (!t) return null;
      reloads = web && (await runtimePlatform()) === "ps5";
      installs = !web && t.selfUpdate === true;
      return checkUpdate(t);
    })
    .catch(() => null);
  return check;
}

type State = { step: "offer" | "updating" | "opened" } | { step: "failed"; reason: string };

export function UpdateToast(props: { onShow: (shown: boolean) => void }) {
  const t = useMessages().update;
  const [version, setVersion] = useState<string | null>(null);
  const [state, setState] = useState<State>({ step: "offer" });
  const [progress, setProgress] = useState<UpdateProgress | null>(null);
  useEffect(() => {
    let live = true;
    void newer().then((v) => live && setVersion(v));
    return () => {
      live = false;
    };
  }, []);
  useEffect(() => {
    if (!version || !installs) return;
    let live = true;
    const sub = events.updateProgress((u) => {
      if (live) setProgress(u);
    });
    return () => {
      live = false;
      void sub.then((unlisten) => unlisten());
    };
  }, [version]);
  const { onShow } = props;
  useEffect(() => onShow(version !== null), [version, onShow]);
  // An always-mounted status region holds the title, so screen readers announce the offer and
  // each change of it (a region that mounts already filled is often not read).
  const announce = (text: string) => (
    <span className="visually-hidden" role="status">
      {text}
    </span>
  );
  // The same shape as below (the region, then the toast), so the region is kept, not remounted.
  if (!version) return <>{announce("")}{null}</>;

  const close = () => setVersion(null);
  const update = async () => {
    setProgress(null);
    setState({ step: "updating" });
    try {
      await api.startUpdate(version);
      // The PS5 reloads by itself and the desktop app restarts into the updated copy.
      if (!reloads && !installs) setState({ step: "opened" });
    } catch (e) {
      setProgress(null);
      setState({ step: "failed", reason: e === UPDATE_TIMEOUT ? t.timeout(version) : errorText(e) });
    }
  };
  // Opening the download answers at once: its buttons just wait, no spinner.
  const spinning = state.step === "updating" && (reloads || installs);
  const busy = state.step === "updating";
  const title = spinning ? t.updating : state.step === "failed" ? t.failed(version) : t.available(version);
  const total = progress?.total ?? null;
  const done = progress?.done ?? 0;
  const pct = total !== null && total > 0 ? Math.min(100, Math.round((done / total) * 100)) : null;

  return (
    <>
      {announce(title)}
      <div className="update-toast card">
        <div className="update-head">
          {spinning ? (
            <span className="spinner" aria-hidden="true" />
          ) : (
            <span className={state.step === "failed" ? "head-icon warn" : "head-icon"}>
              <Icon name={state.step === "failed" ? "alert" : "download"} />
            </span>
          )}
          <span className="update-title">{title}</span>
        </div>
        {spinning && installs ? (
          <div className="update-progress">
            {progress?.stage === "installing" ? (
              <>
                <div className="update-bar installing" role="progressbar" aria-label={t.installingStage}>
                  <div className="update-bar-fill" />
                </div>
                <p className="muted">{t.installingStage}</p>
              </>
            ) : total !== null && total > 0 ? (
              <>
                <progress value={done} max={total} aria-label={t.updating} />
                <p className="muted meta">
                  {prettyBytes(done)} / {prettyBytes(total)} ({pct}%)
                </p>
              </>
            ) : (
              <>
                <div className="update-bar indeterminate" role="progressbar" aria-label={t.updating}>
                  <div className="update-bar-fill" />
                </div>
                <p className="muted meta">{done > 0 ? prettyBytes(done) : t.installingNote}</p>
              </>
            )}
          </div>
        ) : (
          spinning && <p className="muted">{t.updatingNote}</p>
        )}
        {state.step === "opened" && <p className="muted">{web ? t.downloadingCli : t.downloading}</p>}
        {state.step === "failed" && <p className="muted backend">{state.reason}</p>}
        {!spinning && (
          <div className="row end">
            {state.step === "offer" || state.step === "updating" ? (
              <>
                <button className="small" disabled={busy} onClick={close}>
                  {t.later}
                </button>
                <button className="small primary" disabled={busy} onClick={() => void update()}>
                  {t.update}
                </button>
              </>
            ) : state.step === "opened" ? (
              <button className="small" onClick={close}>
                {t.close}
              </button>
            ) : (
              <>
                <button className="small" onClick={close}>
                  {t.close}
                </button>
                <button className="small primary" onClick={() => void update()}>
                  {t.retry}
                </button>
              </>
            )}
          </div>
        )}
      </div>
    </>
  );
}
