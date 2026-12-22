<script lang="ts">
  import { Lock } from '@lucide/svelte';
  import { actions, t } from '../lib/app.svelte';

  const { failed }: { failed: boolean } = $props();

  // Asks on its own when the user is looking, not from the background and not after a refusal.
  const ask = () => {
    if (document.hasFocus() && !failed) void actions.unlock();
  };
  $effect(ask);
</script>

<svelte:window onfocus={ask} />

<main data-tauri-drag-region>
  <div class="ring"><Lock size={30} /></div>
  <h1>{t('lockedTitle')}</h1>
  <!-- svelte-ignore a11y_autofocus -->
  <button class="button primary" autofocus onclick={actions.unlock}>{t('unlock')}</button>
  <p class="error" role="alert">{failed ? t('unlockFailed') : ''}</p>
</main>

<style>
  main { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 14px; height: 100%; }
  .ring { display: grid; place-items: center; width: 84px; height: 84px; border-radius: 50%; color: var(--accent-ink); background: conic-gradient(var(--accent) 75%, var(--line) 0); position: relative; }
  .ring::before { content: ''; position: absolute; inset: 6px; border-radius: 50%; background: var(--bg); }
  .ring :global(svg) { position: relative; }
  h1 { font-size: 16px; font-weight: 650; }
  .error { min-height: 18px; }
</style>
