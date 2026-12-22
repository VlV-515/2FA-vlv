<script lang="ts">
  import { actions, app, t } from '../lib/app.svelte';
  import Modal from './Modal.svelte';

  const { id }: { id: string } = $props();
  const account = $derived(app.list.sections.flatMap((section) => section.accounts).find((row) => row.id === id));
  const close = () => (app.sheet = null);
</script>

<Modal small title={t('deleteTitle')} onclose={close} onsubmit={() => { void actions.remove(id); close(); }}>
  {#if account}<p class="who cut">{account.title}<span class="muted">{account.subtitle && ` · ${account.subtitle}`}</span></p>{/if}
  <p class="muted">{t('deleteMessage')}</p>
  {#snippet footer()}
    <!-- svelte-ignore a11y_autofocus -->
    <button type="button" class="button" autofocus onclick={close}>{t('cancel')}</button>
    <button class="button danger">{t('delete')}</button>
  {/snippet}
</Modal>

<style>
  .who { margin-bottom: 8px; font-weight: 600; }
  .who span { font-weight: 400; }
</style>
