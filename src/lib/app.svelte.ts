/** State of a window. Rust owns the data: actions ask for a change and the new state comes back. */
import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { palette, translate, type TextKey } from './logic';
import type { Codes, Draft, Failure, Folder, LinkName, List, Request, Settings, State, Update } from './types';

export const PANES = ['general', 'security', 'data', 'about'] as const;
export type Pane = (typeof PANES)[number];

const [view, section] = location.hash.slice(1).split('/');
/** Which window this is. */
export const role = view === 'settings' || view === 'popover' ? view : 'main';

const asPane = (name: string | undefined): Pane => PANES.find((pane) => pane === name) ?? 'general';

export type Sheet = { kind: 'editor'; draft: Draft; folders: Folder[] } | { kind: 'folders' } | { kind: 'delete'; id: string } | null;

export const app = $state({
  state: null as State | null,
  list: { total: 0, sections: [] } as List,
  query: '',
  codes: { next: 0, codes: {} } as Codes,
  pane: asPane(section),
  sheet: null as Sheet,
  notice: null as { title: string; message: string } | null,
  toast: '',
  update: { phase: 'idle', version: null, notes: '', percent: 0, error: null } as Update,
});

export const t = (key: TextKey, values?: Record<string, string | number>): string =>
  translate(app.state?.settings.language ?? 'english', key, values);

/** What to tell the user about something that failed. */
export const explain = (failure: Failure): string => [t(failure.key as TextKey), failure.detail].filter(Boolean).join(' ');

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (isTauri()) return invoke<T>(command, args);
  if (!import.meta.env.DEV) throw new Error('The app is not running');
  return (await import('./demo')).demo.invoke(command, args) as Promise<T>;
}

/** Runs a change; if it fails, says why. Returns whether it worked. */
async function run(command: string, args?: Record<string, unknown>): Promise<boolean> {
  try {
    await call(command, args);
    return true;
  } catch (failure) {
    app.notice = { title: '2FA-vlv', message: explain(failure as Failure) };
    return false;
  }
}

let toastTimer = 0;
export function showToast(text: string) {
  app.toast = text;
  clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => (app.toast = ''), 1600);
}

export const newDraft = (): Draft => ({
  id: null, issuer: '', name: '', secret: '', kind: 'totp', algorithm: 'SHA1', digits: 6, period: 30, counter: 0, isFavorite: false, folderId: null,
});

export const actions = {
  async copy(id: string) {
    if (await call<boolean>('copy_code', { id })) showToast(t('copied'));
  },
  reveal: async (id: string) => void schedule(await call<Codes>('reveal', { id })),
  nextCode: (id: string) => run('next_code', { id }),
  move: (id: string, to: number) => run('move_account', { id, to }),
  menu: (id: string) => call('account_menu', { id }),
  remove: (id: string) => run('delete_account', { id }),
  async edit(id?: string) {
    const draft = id ? await call<Draft | null>('account', { id }) : newDraft();
    if (draft) app.sheet = { kind: 'editor', draft, folders: await call<Folder[]>('folders') };
  },
  /** These four throw a `Failure`, shown inside the form. */
  save: (draft: Draft) => call<void>('save_account', { draft }),
  readLink: (link: string) => call<Draft>('read_link', { link }),
  chooseImage: () => call<Draft | null>('choose_image'),
  captureScreen: () => call<Draft | null>('capture_screen'),
  isValidSecret: (secret: string) => call<boolean>('is_valid_secret', { secret }),
  folders: () => call<Folder[]>('folders'),
  addFolder: (name: string) => run('add_folder', { name }),
  renameFolder: (id: string, name: string) => run('rename_folder', { id, name }),
  deleteFolder: (id: string) => run('delete_folder', { id }),
  moveFolder: (id: string, to: number) => run('move_folder', { id, to }),
  importBackup: () => call('import_backup'),
  set: <K extends keyof Settings>(key: K, value: Settings[K]) => run('set_setting', { key, value }),
  setLoginItem: (on: boolean) => run('set_login_item', { on }),
  lock: () => call('lock_now'),
  unlock: () => call('unlock'),
  reload: () => call('reload'),
  show: (window: 'main' | 'settings') => call('show', { window }),
  closePopover: () => call('close_popover'),
  open: (link: LinkName) => call('open_link', { link }),
  revealVault: () => call('reveal_vault'),
  checkUpdate: () => call('check_update'),
  installUpdate: () => call('install_update'),
};

let codeTimer = 0;
/** Shows the codes and asks for the next ones when the first of them expires. */
function schedule(codes: Codes) {
  app.codes = codes;
  clearTimeout(codeTimer);
  const wait = codes.next * 1000 - Date.now();
  if (app.list.total) codeTimer = window.setTimeout(() => void refreshCodes(), Math.max(wait, 0) + 15);
}
const refreshCodes = async () => schedule(await call<Codes>('codes'));

export async function refreshList() {
  if (role === 'settings') return;
  app.list = await call<List>('list', { query: app.query });
  await refreshCodes();
}

async function receive(state: State) {
  if (state.locked) app.sheet = app.notice = null;
  app.state = state;
  await refreshList();
  if (!state.locked) await answerRequest();
}

/** Menus and other windows leave here what this one has to show. */
async function answerRequest() {
  if (role !== 'main') return;
  const request = await call<Request | null>('take_request');
  if (request?.kind === 'imported') app.notice = { title: t('importTitle'), message: t('importSummary', request.summary) };
  else if (request?.kind === 'importFailed') app.notice = { title: t('importFailedTitle'), message: t('importFailed') };
  // A form with unsaved data is not replaced.
  else if (request && app.sheet?.kind === 'editor') return;
  else if (request?.kind === 'add') await actions.edit();
  else if (request?.kind === 'edit') await actions.edit(request.id);
  else if (request?.kind === 'folders') app.sheet = { kind: 'folders' };
}

const refreshUpdate = async () => void (app.update = await call<Update>('update_status'));

export async function start() {
  const light = matchMedia('(prefers-color-scheme: light)');
  const paint = () => (document.documentElement.dataset.theme = palette(app.state?.settings.theme ?? 'system', light.matches));
  paint();
  light.addEventListener('change', paint);
  $effect.root(() => {
    $effect(() => {
      paint();
      document.documentElement.lang = app.state?.settings.language === 'spanish' ? 'es' : 'en';
    });
    $effect(() => void call('set_editing', { editing: app.sheet?.kind === 'editor' }));
  });

  if (isTauri()) {
    const here = { target: role };
    await Promise.all([
      listen<State>('state', (event) => void receive(event.payload)),
      listen('update', () => void refreshUpdate()),
      listen<string>('pane', (event) => (app.pane = asPane(event.payload)), here),
      listen('request', () => void answerRequest(), here),
      listen<string>('delete', (event) => (app.sheet = { kind: 'delete', id: event.payload }), here),
      listen('copied', () => showToast(t('copied')), here),
      listen<Failure>('failure', (event) => (app.notice = { title: '2FA-vlv', message: explain(event.payload) }), here),
    ]);
  } else if (import.meta.env.DEV) {
    (await import('./demo')).demo.listen((state) => void receive(state));
  }
  // The timer sleeps with the Mac; the codes may be old when the window is seen again.
  document.addEventListener('visibilitychange', () => {
    if (!document.hidden && app.state && role !== 'settings') void refreshCodes();
  });
  addEventListener('focus', async () => {
    if (role === 'settings') app.state = await call<State>('state');
  });
  if (role === 'settings') await refreshUpdate();
  await receive(await call<State>('state'));
}
