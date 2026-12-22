<script lang="ts">
  import { TriangleAlert } from '@lucide/svelte';
  import { actions, app, t } from '../lib/app.svelte';

  const { problem }: { problem: 'damaged' | 'keychainLocked' } = $props();
</script>

<main data-tauri-drag-region>
  <TriangleAlert size={36} />
  <h1>{t(`${problem}Title`)}</h1>
  <p class="muted">{t(problem)}</p>
  {#if problem === 'damaged'}<p class="hint mono selectable">{app.state?.vaultPath}</p>{/if}
  <div>
    {#if problem === 'damaged'}<button class="button" onclick={actions.revealVault}>{t('revealVault')}</button>{/if}
    <button class="button primary" onclick={actions.reload}>{t('tryAgain')}</button>
  </div>
</main>

<style>
  main { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 10px; height: 100%; padding: 32px; text-align: center; }
  main > :global(svg) { color: var(--accent-ink); }
  h1 { font-size: 16px; font-weight: 650; }
  p { max-width: 320px; overflow-wrap: anywhere; }
  div { display: flex; gap: 8px; margin-top: 8px; }
</style>
