import type { IpcCommand, IpcCommandMap, IpcEvent, IpcEventMap } from "./types.js";

export type UnlistenFn = () => void;

export function invoke<K extends IpcCommand>(
  cmd: K,
  ...args: Record<string, never> extends IpcCommandMap[K]["args"]
    ? [args?: IpcCommandMap[K]["args"]]
    : [args: IpcCommandMap[K]["args"]]
): Promise<IpcCommandMap[K]["result"]>;
export function invoke<T = unknown>(
  cmd: string,
  args?: Record<string, unknown>,
): Promise<T>;

export function listen<E extends IpcEvent>(
  event: E,
  handler: (event: { payload: IpcEventMap[E] }) => void,
): Promise<UnlistenFn>;
export function listen<T = unknown>(
  event: string,
  handler: (event: { payload: T }) => void,
): Promise<UnlistenFn>;
