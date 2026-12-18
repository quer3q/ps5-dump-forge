// Storage: the File explorer.

import type { SourceSelection } from "./common";
import { Files } from "./Files";
import type { Action } from "./jobs";

export type HandOff = (e: { path: string; kind: SourceSelection["kind"] }) => void;

export function Storage(props: {
  visible: boolean;
  onEdit: HandOff;
  onConvert: HandOff;
  dispatch: (a: Action) => void;
  onConnect?: () => void;
}) {
  return (
    <div className="screen storage">
      <Files visible={props.visible} dispatch={props.dispatch} onConnect={props.onConnect} onEdit={props.onEdit} onConvert={props.onConvert} />
    </div>
  );
}
