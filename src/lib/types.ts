/** What Rust sends. Mirrors `src-tauri/src/commands.rs` and `model.rs`. */
export type Language = 'english' | 'spanish';
export type Theme = 'system' | 'dark' | 'light';
export type Kind = 'totp' | 'hotp' | 'steam';
export type Algorithm = 'SHA1' | 'SHA256' | 'SHA512';

export interface Settings {
  language: Language;
  theme: Theme;
  hideCodes: boolean;
  useKeychain: boolean;
  lockEnabled: boolean;
  autoLockMinutes: number;
  clearClipboard: boolean;
  clearClipboardSeconds: number;
  showMenuBarIcon: boolean;
  globalHotKey: boolean;
  autoUpdate: boolean;
}

export interface Update {
  phase: 'idle' | 'checking' | 'latest' | 'found' | 'downloading' | 'ready' | 'installing';
  version: string | null;
  /** Markdown. */
  notes: string;
  percent: number;
  error: Failure | null;
}

export interface State {
  settings: Settings;
  locked: boolean;
  unlockFailed: boolean;
  problem: 'damaged' | 'keychainLocked' | 'keptInFile' | null;
  hotKeyTaken: boolean;
  loginItem: 'off' | 'on' | 'approval';
  vaultPath: string;
  version: string;
}

export interface Row {
  id: string;
  title: string;
  subtitle: string;
  kind: Kind;
  period: number;
  badge: string;
  dark_letter: boolean;
}

export interface Section {
  /** `favorites`, `unfiled` or the identifier of a folder. */
  id: string;
  name: string | null;
  accounts: Row[];
}

export interface List {
  total: number;
  sections: Section[];
}

/** Times are seconds since 1970. */
export interface Codes {
  next: number;
  codes: Record<string, { valid: boolean; code: string | null; expires: number }>;
}

export interface Folder {
  id: string;
  name: string;
}

export interface Draft {
  id: string | null;
  issuer: string;
  name: string;
  secret: string;
  kind: Kind;
  algorithm: Algorithm;
  digits: number;
  period: number;
  counter: number;
  isFavorite: boolean;
  folderId: string | null;
}

export interface Failure {
  key: string;
  detail: string;
}

export type Request =
  | { kind: 'add' }
  | { kind: 'edit'; id: string }
  | { kind: 'folders' }
  | { kind: 'imported'; summary: { added: number; duplicates: number; skipped: number } }
  | { kind: 'importFailed' };

export type LinkName = 'profile' | 'project' | 'sourceforge' | 'releases' | 'license';
