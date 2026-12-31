<script lang="ts">
  import { actions, app, explain, t } from '../lib/app.svelte';
  import type { State } from '../lib/types';
  import Switch from './Switch.svelte';

  const { state: shared }: { state: State } = $props();
  const update = $derived(app.update);
  const busy = $derived(['checking', 'downloading', 'installing'].includes(update.phase));
  /** The notes are Markdown, and are shown as plain text. */
  const notes = $derived(update.notes.replace(/^#+ /gm, '').replaceAll('**', ''));
</script>

<section class="group">
  <h2>{t('updatesSection')}</h2>
  <div class="card">
    <Switch label={t('autoUpdate')} hint={t('autoUpdateHint')} on={shared.settings.autoUpdate} onchange={(on) => actions.set('autoUpdate', on)} />
    <div class="line">
      <span role="status">{t('version')} {shared.version}{#if update.phase === 'latest'}<span class="hint latest">{t('updateNone')}</span>{/if}</span>
      <button class="button" disabled={busy} onclick={() => void actions.checkUpdate()}>{t(update.phase === 'checking' ? 'updateChecking' : 'updateCheck')}</button>
    </div>
  </div>
  {#if update.error}<p class="wrong" role="alert">{explain(update.error)}</p>{/if}
  {#if update.version}
    <div class="card new">
      <h3>{t('updateTitle', { version: update.version })}</h3>
      {#if notes}<div class="notes selectable">{notes}</div>{/if}
      {#if update.phase === 'downloading'}
        <progress max="100" value={update.percent} aria-label={t('updateDownloading', { percent: update.percent })}></progress>
        <p class="muted">{t('updateDownloading', { percent: update.percent })}</p>
      {/if}
      <button class="button" disabled={busy} onclick={() => void actions.installUpdate()}>{t(update.phase === 'installing' ? 'updateInstalling' : 'updateNow')}</button>
    </div>
  {/if}
</section>

<style>
  section { margin-bottom: 18px; }
  .latest { display: block; }
  .new { display: grid; justify-items: start; gap: 10px; padding: 14px; margin-top: 10px; }
  h3 { font-size: 14px; }
  .notes { justify-self: stretch; max-height: 180px; overflow: auto; white-space: pre-wrap; overflow-wrap: anywhere; font-size: 12px; }
  progress { width: 100%; accent-color: var(--accent); }
  .wrong { color: var(--danger); margin-top: 8px; }
</style>
