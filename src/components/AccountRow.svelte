<script lang="ts">
  import { Check, Copy, Ellipsis, Eye, RotateCw, TriangleAlert } from '@lucide/svelte';
  import { actions, app, t } from '../lib/app.svelte';
  import { clock } from '../lib/clock.svelte';
  import { grouped } from '../lib/logic';
  import type { Row } from '../lib/types';
  import Ring from './Ring.svelte';

  const { account }: { account: Row } = $props();
  const current = $derived(app.codes.codes[account.id]);
  const urgent = $derived(account.kind !== 'hotp' && !!current && current.expires - clock.now <= 5);
  let copied = $state(false);

  async function copy() {
    await actions.copy(account.id);
    copied = true;
    setTimeout(() => (copied = false), 1200);
  }
</script>

<span class={['badge', { dark: account.dark_letter }]} style:background={account.badge} title={t('reorderHint')} aria-hidden="true">{account.title.trim().charAt(0).toUpperCase()}</span>
<span class="names">
  <span class="title cut">{account.title}</span>
  {#if account.subtitle}<span class="subtitle cut" title={account.subtitle}>{account.subtitle}</span>{/if}
</span>

{#if current && !current.valid}
  <span class="invalid"><TriangleAlert size={14} />{t('invalidSecretRow')}</span>
{:else if current}
  {#if current.code === null}
    <button class="reveal" onclick={() => actions.reveal(account.id)}><Eye size={14} />{t('codeHidden')}</button>
  {:else}
    <button class={['code mono', { urgent, copied }]} title={t('copyCode')} onclick={copy}>{grouped(current.code, account.kind)}</button>
  {/if}
  <button class={['icon-button', { copied }]} title={t('copyCode')} aria-label="{t('copyCode')}: {account.title}" onclick={copy}>
    {#if copied}<Check size={15} />{:else}<Copy size={15} />{/if}
  </button>
{/if}
<button class="icon-button more" title={t('more')} aria-label="{t('more')}: {account.title}" aria-haspopup="menu" onclick={() => actions.menu(account.id)}><Ellipsis size={16} /></button>
{#if current?.valid}
  {#if account.kind === 'hotp'}
    <button class="icon-button next" title={t('nextCode')} aria-label="{t('nextCode')}: {account.title}" onclick={() => actions.nextCode(account.id)}><RotateCw size={15} /></button>
  {:else}
    <Ring expires={current.expires} period={account.period} />
  {/if}
{/if}

<style>
  .badge { flex: none; display: grid; place-items: center; width: 34px; height: 34px; border-radius: 10px; box-shadow: inset 0 0 0 1px #ffffff24; color: #fff; font-size: 15px; font-weight: 700; }
  .badge.dark { color: #111; }
  .names { flex: 1; display: grid; gap: 1px; }
  .title { font-weight: 600; }
  .subtitle { color: var(--muted); font-size: 11.5px; }
  .code { word-spacing: -0.32em; padding: 2px 6px; margin-right: -4px; border-radius: 7px; font-size: 19px; font-weight: 600; letter-spacing: 0.01em; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .code:hover { background: var(--line); }
  .code.urgent { color: var(--danger); }
  .copied, .code.copied { color: var(--added); }
  .reveal { display: inline-flex; align-items: center; gap: 6px; padding: 5px 9px; border-radius: 8px; border: 1px dashed var(--line); color: var(--muted); font-size: 12px; white-space: nowrap; }
  .reveal:hover { color: var(--ink); border-color: var(--muted); }
  .invalid { display: inline-flex; align-items: center; gap: 5px; color: var(--danger); font-size: 12px; white-space: nowrap; }
  .icon-button { width: 26px; height: 26px; }
  .icon-button:hover:not(:disabled) { background: var(--line); }
  .more { margin-left: -8px; }
  .next { width: 30px; height: 30px; }
</style>
