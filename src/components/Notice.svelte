<script lang="ts">
  import { app, t } from '../lib/app.svelte';
  import Modal from './Modal.svelte';

  const { title, message }: { title: string; message: string } = $props();
  const close = () => (app.notice = null);
</script>

<Modal small {title} onclose={close}>
  <p class="muted selectable">{message}</p>
  {#snippet footer()}
    <!-- svelte-ignore a11y_autofocus -->
    <button class="button primary" autofocus>{t('ok')}</button>
  {/snippet}
</Modal>
