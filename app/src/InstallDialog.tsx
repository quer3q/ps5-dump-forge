// The one "Install this package?" question and the install job it starts on this device.

import { prettyBytes, type ConvertRequest, type PackageContent, type PackagePlatform } from "./api";
import { basename, Modal, openOverlay } from "./common";
import { gameTitle, useMessages } from "./i18n";
import { Icon } from "./icons";
import { readable } from "./peers";

/** What the question shows; a fact left out is not shown. */
export interface InstallInfo {
  path: string;
  size?: number | null;
  title_name?: string | null;
  title_names?: Record<string, string>;
  title_id?: string | null;
  version?: string | null;
  content?: PackageContent;
  platform?: PackagePlatform;
  /** Another device installs it (Connect's Install pkg): its name. */
  device?: string;
}

/** One question for any number of packages. */
/** The name a package goes by: its title, else its title ID, else its file name. */
export const packageLabel = (i: InstallInfo): string => gameTitle(i.title_names, i.title_name ?? null) || i.title_id || basename(i.path);

export function confirmInstall(infos: InstallInfo[]): Promise<boolean> {
  return new Promise((resolve) => {
    let yes = false;
    openOverlay(
      (close) => (
        <InstallDialog
          infos={infos}
          close={close}
          onYes={() => {
            yes = true;
            close();
          }}
        />
      ),
      () => resolve(yes),
    );
  });
}

/** An install job's request (core ignores `source`, `output` and `format` for it). */
export function installRequest(path: string): ConvertRequest {
  return {
    source: "",
    format: "folder",
    output: "",
    compression_threads: null,
    inner: null,
    remove_backport: false,
    full_verify: false,
    install: path,
  };
}

function InstallDialog(props: { infos: InstallInfo[]; close: () => void; onYes: () => void }) {
  const t = useMessages().install;
  const many = props.infos.length > 1;
  const i = props.infos[0];
  // One device for all, else each package names its own.
  const devices = new Set(props.infos.map((x) => x.device));
  const device = devices.size === 1 ? i.device : undefined;
  const total = props.infos.reduce((n, x) => n + (x.size ?? 0), 0);
  const title = gameTitle(i.title_names, i.title_name ?? null);
  const known: [string, string | null | undefined, boolean][] = [
    [t.file, readable(i.path), true],
    [t.game, title, false],
    [t.titleId, i.title_id, false],
    [t.version, i.version, false],
    [t.size, typeof i.size === "number" ? prettyBytes(i.size) : null, false],
  ];
  const facts = known.filter((f): f is [string, string, boolean] => !!f[1]);
  // A patch or an add-on installs beside the game; a game (or an unreadable package) may replace the one installed.
  const reinstall = props.infos.some((x) => x.content !== "patch" && x.content !== "additional_content");
  return (
    <Modal close={props.close} className="modal card" role="alertdialog" labelledBy="inst-title" describedBy="inst-text">
      <div className="modal-head">
        <span className="head-icon">
          <Icon name="package" />
        </span>
        <h2 id="inst-title" dir="auto">
          {many ? t.titleMany(props.infos.length, device) : device ? t.titleOn(device) : t.title}
        </h2>
      </div>
      {many ? (
        <>
          <details className="fold">
            <summary>{t.showList(props.infos.length)}</summary>
            <ul className="install-list">
              {props.infos.map((x) => (
                <li key={x.path}>
                  <span dir="auto">{packageLabel(x)}</span>
                  <span className="muted">
                    {devices.size > 1 && x.device && <bdi>{x.device} · </bdi>}
                    {typeof x.size === "number" && <bdi>{prettyBytes(x.size)}</bdi>}
                  </span>
                </li>
              ))}
            </ul>
          </details>
          {total > 0 && (
            <p className="muted">
              {t.total}: <bdi>{prettyBytes(total)}</bdi>
            </p>
          )}
        </>
      ) : (
        <dl className="tiles device-facts">
          {facts.map(([label, value, path]) => (
            <div className={path || label === t.game ? "tile wide" : "tile"} key={label}>
              <dt>{label}</dt>
              <dd className={path ? "mono" : undefined} dir={path ? "ltr" : "auto"}>
                {value}
              </dd>
            </div>
          ))}
        </dl>
      )}
      <div id="inst-text">
        <p className="muted">{t.text}</p>
        {reinstall && (
          <p className="note-line warn">
            <Icon name="warn" />
            <span>{t.reinstall}</span>
          </p>
        )}
      </div>
      <div className="row end">
        <button autoFocus onClick={props.close}>
          {t.cancel}
        </button>
        <button className="primary" onClick={props.onYes}>
          <Icon name="download" />
          {t.confirm}
        </button>
      </div>
    </Modal>
  );
}
