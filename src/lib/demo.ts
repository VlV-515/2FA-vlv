/** Fictional data to review the interface in a browser, without the app (`npm run dev`). */
import type { Codes, Draft, Failure, Folder, Kind, List, Request, Row, State } from './types';

const row = (id: string, title: string, subtitle: string, badge: string, kind: Kind = 'totp', dark_letter = false): Row => ({
  id, title, subtitle, kind, period: 30, badge, dark_letter,
});

const parameters = new URLSearchParams(location.search);
const state: State = {
  settings: {
    language: parameters.get('language') === 'spanish' ? 'spanish' : 'english',
    theme: (parameters.get('theme') as State['settings']['theme']) ?? 'system',
    hideCodes: false, useKeychain: true, lockEnabled: parameters.has('lock'), autoLockMinutes: 5,
    clearClipboard: true, clearClipboardSeconds: 30, showMenuBarIcon: true, globalHotKey: false, autoUpdate: true,
  },
  locked: parameters.has('locked'),
  unlockFailed: false,
  problem: (parameters.get('problem') as State['problem']) ?? null,
  hotKeyTaken: false,
  loginItem: 'off',
  vaultPath: '~/Library/Application Support/2FA/vault.json',
  version: '0.0.0',
};
const folders: Folder[] = [{ id: 'work', name: 'Work' }];
const places: { id: string; accounts: Row[] }[] = [
  { id: 'favorites', accounts: [row('1', 'GitHub', 'ana@example.com', '#24292f'), row('2', 'Google', 'ana.demo@example.com', '#4285f4')] },
  { id: 'work', accounts: [row('3', 'Amazon Web Services', 'team@example.com', '#ff9900', 'totp', true), row('4', 'Acme VPN', 'a.rivera', '#3c7a85', 'hotp')] },
  { id: 'unfiled', accounts: [row('5', 'Discord', 'ana', '#5865f2'), row('6', 'Steam', 'ana_plays', '#1b2838', 'steam'), row('7', 'Dropbox', 'ana@example.com', '#0061ff')] },
];
const revealed = new Set<string>();
let request: Request | null = null;
let notify: (state: State) => void = () => {};

function list(query: string): List {
  const text = query.trim().toLowerCase();
  const sections = places
    .map(({ id, accounts }) => ({
      id,
      name: folders.find((folder) => folder.id === id)?.name ?? null,
      accounts: accounts.filter((a) => `${a.title} ${a.subtitle}`.toLowerCase().includes(text)),
    }))
    .filter((section) => section.accounts.length || (section.name && !text));
  return { total: parameters.has('empty') ? 0 : places.flatMap((p) => p.accounts).length, sections };
}

function codes(): Codes {
  const now = Date.now() / 1000;
  const expires = Math.ceil((now + 0.001) / 30) * 30;
  const code = ({ id, kind }: Row) => {
    const value = (Math.imul(expires / 30, 2654435761) ^ Math.imul(Number(id) || 9, 40503)) >>> 0;
    return kind === 'steam' ? 'R4K9T' : String(value % 1_000_000).padStart(6, '0');
  };
  const all = places.flatMap((place) => place.accounts);
  return {
    next: expires,
    codes: Object.fromEntries(all.map((a) => [a.id, { valid: true, code: state.settings.hideCodes && !revealed.has(a.id) ? null : code(a), expires }])),
  };
}

const fail = (key: string): never => {
  throw { key, detail: '' } satisfies Failure;
};

const commands: Record<string, (args: never) => unknown> = {
  list: ({ query }: { query: string }) => list(query),
  codes,
  update_status: () => ({
    phase: parameters.has('update') ? 'found' : 'idle',
    version: parameters.has('update') ? '9.0.0' : null,
    notes: parameters.has('update') ? '- A fictional change' : '',
    percent: 0,
    error: null,
  }),
  reveal: ({ id }: { id: string }) => (revealed.add(id), codes()),
  copy_code: () => true,
  folders: () => folders,
  is_valid_secret: ({ secret }: { secret: string }) => /^[A-Z2-7 =-]{2,}$/i.test(secret),
  account: ({ id }: { id: string }): Draft | null => {
    const found = places.flatMap((p) => p.accounts).find((a) => a.id === id);
    return found ? { id, issuer: found.title, name: found.subtitle, secret: 'JBSWY3DPEHPK3PXP', kind: found.kind, algorithm: 'SHA1', digits: 6, period: 30, counter: 0, isFavorite: false, folderId: null } : null;
  },
  read_link: ({ link }: { link: string }) => (link.startsWith('otpauth://') ? { ...(commands.account({ id: '1' } as never) as Draft), id: null } : fail('uriInvalid')),
  choose_image: () => fail('qrNotFound'),
  capture_screen: () => null,
  take_request: () => { const taken = request; request = null; return taken; },
  import_backup: () => (request = { kind: 'imported', summary: { added: 3, duplicates: 1, skipped: 0 } }),
  set_setting: ({ key, value }: { key: string; value: never }) => ((state.settings as unknown as Record<string, unknown>)[key] = value),
  set_login_item: ({ on }: { on: boolean }) => (state.loginItem = on ? 'on' : 'off'),
  lock_now: () => (state.locked = true),
  unlock: () => (state.locked = false),
  move_account: ({ id, to }: { id: string; to: number }) => {
    const place = places.find((p) => p.accounts.some((a) => a.id === id))!;
    const [moved] = place.accounts.splice(place.accounts.findIndex((a) => a.id === id), 1);
    place.accounts.splice(to, 0, moved);
  },
  add_folder: ({ name }: { name: string }) => {
    const id = `f${folders.length}`;
    folders.push({ id, name });
    places.splice(-1, 0, { id, accounts: [] });
  },
};
const READS = ['state', 'list', 'codes', 'folders', 'account', 'is_valid_secret', 'take_request', 'set_editing', 'reveal', 'copy_code', 'update_status'];

export const demo = {
  async invoke(command: string, args: unknown = {}): Promise<unknown> {
    const result = commands[command]?.(args as never);
    if (command === 'state') return structuredClone(state);
    if (!READS.includes(command)) notify(structuredClone(state));
    return structuredClone(result);
  },
  listen: (callback: (state: State) => void) => (notify = callback),
};
