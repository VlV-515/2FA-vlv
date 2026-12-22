<script lang="ts">
  import { ChevronRight, CircleCheck, Image, Scan, TriangleAlert } from '@lucide/svelte';
  import { untrack } from 'svelte';
  import { actions, app, explain, t } from '../lib/app.svelte';
  import type { TextKey } from '../lib/logic';
  import type { Draft, Failure, Folder } from '../lib/types';
  import Modal from './Modal.svelte';
  import Segments from './Segments.svelte';

  type Mode = 'manual' | 'link' | 'qr';
  const props: { draft: Draft; folders: Folder[] } = $props();
  const draft = $state(untrack(() => ({ ...props.draft })));

  const isUnusual = () => draft.kind !== 'totp' || draft.algorithm !== 'SHA1' || draft.digits !== 6 || draft.period !== 30;
  let mode = $state<Mode>('manual');
  let advanced = $state(untrack(isUnusual));
  let link = $state('');
  let info = $state('');
  let error = $state('');
  let busy = $state(false);
  let secretValid = $state(true);

  const named = $derived(!!(draft.issuer.trim() || draft.name.trim()));
  const canSave = $derived(mode === 'manual' && named && !!draft.secret && secretValid && !busy);
  const close = () => (app.sheet = null);

  $effect(() => {
    const secret = draft.secret;
    void actions.isValidSecret(secret).then((valid) => {
      if (secret === draft.secret) secretValid = valid;
    });
  });

  /** Runs a step that may fail, and shows why it did. */
  async function attempt(step: () => Promise<void>) {
    busy = true;
    error = info = '';
    try {
      await step();
    } catch (failure) {
      error = explain(failure as Failure);
    } finally {
      busy = false;
    }
  }

  const read = (source: () => Promise<Draft | null>, message: TextKey) =>
    attempt(async () => {
      const found = await source();
      if (!found) return;
      // What a link does not carry stays as the user left it.
      Object.assign(draft, found, { id: null, isFavorite: draft.isFavorite, folderId: draft.folderId });
      advanced = isUnusual();
      mode = 'manual';
      info = t(message);
    });

  function submit() {
    if (mode === 'link') void read(() => actions.readLink(link), 'linkLoaded');
    else if (canSave) {
      void attempt(async () => {
        await actions.save($state.snapshot(draft));
        close();
      });
    }
  }
</script>

<Modal title={t(draft.id ? 'editAccountTitle' : 'addAccountTitle')} onclose={close} onsubmit={submit}>
  {#if !draft.id}
    <div class="modes">
      <Segments name="mode" label={t('addAccountTitle')} value={mode} onselect={(next: Mode) => { mode = next; error = info = ''; }}
        options={[{ value: 'manual', text: t('modeManual') }, { value: 'link', text: t('modeURI') }, { value: 'qr', text: t('modeQR') }]} />
    </div>
  {/if}

  {#if info}<p class="message good" role="status"><CircleCheck size={14} />{info}</p>{/if}
  {#if error}<p class="message error" role="alert"><TriangleAlert size={14} />{error}</p>{/if}

  {#if mode === 'link'}
    <p class="muted">{t('uriHint')}</p>
    <!-- svelte-ignore a11y_autofocus -->
    <input class="field mono" autofocus aria-label={t('uriLabel')} placeholder="otpauth://totp/..." spellcheck="false" autocomplete="off" bind:value={link} />
    <button class="button wide" disabled={!link.trim() || busy}>{t('uriUse')}</button>
  {:else if mode === 'qr'}
    <p class="muted">{t('qrHint')}</p>
    <div class="sources">
      <button type="button" disabled={busy} onclick={() => read(actions.chooseImage, 'qrLoaded')}><Image size={22} />{t('qrChooseImage')}</button>
      <button type="button" disabled={busy} onclick={() => read(actions.captureScreen, 'qrLoaded')}><Scan size={22} />{t('qrCaptureScreen')}</button>
    </div>
  {:else}
    <div class="fields">
      <!-- svelte-ignore a11y_autofocus -->
      <label>{t('service')}<input class="field" autofocus placeholder={t('servicePlaceholder')} autocomplete="off" spellcheck="false" bind:value={draft.issuer} /></label>
      <label>{t('accountName')}<input class="field" placeholder={t('accountPlaceholder')} autocomplete="off" autocapitalize="off" spellcheck="false" bind:value={draft.name} /></label>
      <label>{t('secretKey')}
        <input class="field mono" placeholder={t('secretPlaceholder')} autocomplete="off" autocapitalize="characters" spellcheck="false" aria-invalid={!!draft.secret && !secretValid} aria-describedby="secret-error" bind:value={draft.secret} />
        <span id="secret-error" class="error" role="alert">{draft.secret && !secretValid ? t('secretInvalid') : ''}</span>
      </label>
      <div class="pair">
        <label>{t('folder')}
          <select class="field" bind:value={draft.folderId}>
            <option value={null}>{t('noFolder')}</option>
            {#each props.folders as folder (folder.id)}<option value={folder.id}>{folder.name}</option>{/each}
          </select>
        </label>
        <label class="check"><input type="checkbox" bind:checked={draft.isFavorite} />{t('favorite')}</label>
      </div>
      <button type="button" class="disclosure" aria-expanded={advanced} onclick={() => (advanced = !advanced)}><ChevronRight size={14} />{t('advanced')}</button>
      {#if advanced}
        <div class="grid">
          <label class="full">{t('type')}
            <select class="field" bind:value={draft.kind}>
              <option value="totp">{t('typeTOTP')}</option>
              <option value="hotp">{t('typeHOTP')}</option>
              <option value="steam">{t('typeSteam')}</option>
            </select>
          </label>
          <label>{t('algorithm')}
            <select class="field" disabled={draft.kind === 'steam'} bind:value={draft.algorithm}>
              {#each ['SHA1', 'SHA256', 'SHA512'] as name (name)}<option>{name}</option>{/each}
            </select>
          </label>
          <label>{t('digits')}<input class="field" type="number" min="4" max="10" required disabled={draft.kind === 'steam'} bind:value={draft.digits} /></label>
          {#if draft.kind === 'hotp'}
            <label>{t('counter')}<input class="field" type="number" min="0" required bind:value={draft.counter} /></label>
          {:else}
            <label>{t('period')}<input class="field" type="number" min="1" max="3600" required bind:value={draft.period} /></label>
          {/if}
        </div>
      {/if}
    </div>
  {/if}

  {#snippet footer()}
    <button type="button" class="button" onclick={close}>{t('cancel')}</button>
    <button class="button primary" disabled={!canSave}>{t('save')}</button>
  {/snippet}
</Modal>

<style>
  .modes { display: flex; justify-content: center; margin-bottom: 14px; }
  .message { display: flex; align-items: center; gap: 7px; margin-bottom: 10px; }
  .good { color: var(--added); font-size: 12px; }
  .fields { display: grid; gap: 12px; }
  label { display: grid; gap: 5px; color: var(--muted); font-size: 12px; font-weight: 500; }
  label :global(.field) { color: var(--ink); font-size: 13px; font-weight: 400; }
  #secret-error:empty { display: none; }
  .pair { display: flex; align-items: end; gap: 18px; }
  .pair label:first-child { flex: 1; }
  .check { display: flex; align-items: center; gap: 7px; height: 32px; color: var(--ink); font-size: 13px; }
  .check input { width: 15px; height: 15px; margin: 0; accent-color: var(--accent); }
  .disclosure { display: flex; align-items: center; gap: 5px; justify-self: start; padding: 2px 6px 2px 0; border-radius: 6px; color: var(--muted); font-weight: 600; font-size: 12px; }
  .disclosure:hover { color: var(--ink); }
  .disclosure[aria-expanded='true'] :global(svg) { transform: rotate(90deg); }
  .grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 12px; }
  .full { grid-column: 1 / -1; }
  .wide { width: 100%; margin-top: 10px; }
  p.muted { margin-bottom: 12px; }
  .sources { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
  .sources button { display: grid; justify-items: center; gap: 9px; padding: 24px 10px; border: 1px dashed var(--line); border-radius: 12px; background: var(--bg); font-weight: 500; }
  .sources button:hover:not(:disabled) { border-color: var(--accent); }
  .sources :global(svg) { color: var(--accent-ink); }
</style>
