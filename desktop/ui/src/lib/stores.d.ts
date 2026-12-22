import type { Writable } from "svelte/store";
import type {
  DownloadItem,
  FilterStatus,
  Folder,
  LibrarySnapshot,
  NavState,
  Settings,
  Tab,
} from "./types.js";

export declare const tabsStore: Writable<Tab[]>;
export declare const foldersStore: Writable<Folder[]>;
export declare const activeTabIdStore: Writable<number | null>;
export declare const navStore: Writable<NavState>;
export declare const settingsStore: Writable<Settings>;
export declare const libraryStore: Writable<LibrarySnapshot>;
export declare const downloadsStore: Writable<DownloadItem[]>;
export declare const filterStatusStore: Writable<FilterStatus>;
export declare const dataStatusStore: Writable<string>;
