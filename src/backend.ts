import { invoke } from "@tauri-apps/api/core";

export type Place = "background" | "folders" | "files";
export type Contexts = Record<Place, boolean>;
export type Action = "openApp" | "newFile" | "copyPath" | "copyName";
export type ExtensionStatus = "on" | "off" | "missing";

export interface AppInfo {
  id: string;
  name: string;
  path: string;
  system: boolean;
  suggestion: { reason: string; contexts: Contexts; score: number } | null;
}

export interface MenuItem {
  id: string;
  action: Action;
  label: string;
  contexts: Contexts;
  bundleId: string | null;
  path: string | null;
  terminal: boolean;
  onlyMatching: boolean;
  types: string[];
  extensions: string[];
  fileName: string | null;
}

export interface Config {
  enabled: boolean;
  grouped: boolean;
  showIcons: boolean;
  items: MenuItem[];
}

export interface Snapshot {
  apps: AppInfo[];
  config: Config;
  extension: ExtensionStatus;
}

export const backend = {
  scan: () => invoke<Snapshot>("scan"),
  addApp: (id: string) => invoke<Config>("add_app", { id }),
  addAction: (action: Action) => invoke<Config>("add_action", { action }),
  saveConfig: (config: Config) => invoke<Config>("save_config", { config }),
  itemsForFile: (extension: string) => invoke<string[]>("items_for_file", { extension }),
  appIcon: (id: string) => invoke<string | null>("app_icon", { id }),
  extensionStatus: () => invoke<ExtensionStatus>("extension_status"),
  enableExtension: () => invoke<ExtensionStatus>("enable_extension"),
  openExtensionSettings: () => invoke<void>("open_extension_settings"),
};
