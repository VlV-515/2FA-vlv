<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    onclose: () => void;
    children: Snippet;
    /** The buttons at the bottom. */
    footer: Snippet;
    onsubmit?: () => void;
    small?: boolean;
  }
  const { title, onclose, children, footer, onsubmit, small = false }: Props = $props();

  const open = (dialog: HTMLDialogElement) => {
    dialog.showModal();
  };
</script>

<dialog class={{ small }} aria-labelledby="modal-title" {@attach open} oncancel={(event) => { event.preventDefault(); onclose(); }}>
  <form onsubmit={(event) => { event.preventDefault(); (onsubmit ?? onclose)(); }}>
    <h2 id="modal-title">{title}</h2>
    <div class="body">{@render children()}</div>
    <footer>{@render footer()}</footer>
  </form>
</dialog>

<style>
  dialog {
    width: min(440px, calc(100vw - 24px));
    max-height: calc(100vh - 24px);
    margin: auto;
    padding: 0;
    border: 1px solid var(--line);
    border-radius: 16px;
    background: var(--panel);
    color: var(--ink);
    box-shadow: var(--shadow);
    overflow: hidden;
  }
  dialog[open] { display: flex; }
  .small { width: min(340px, calc(100vw - 24px)); }
  dialog::backdrop { background: var(--scrim); }
  form { display: flex; flex-direction: column; flex: 1; max-height: inherit; }
  h2 { padding: 18px 20px 0; font-size: 16px; font-weight: 650; letter-spacing: -0.01em; }
  .body { flex: 1; overflow-y: auto; padding: 12px 20px 4px; }
  footer { display: flex; justify-content: flex-end; gap: 8px; padding: 14px 20px 18px; }
  @media (prefers-reduced-motion: no-preference) {
    dialog { animation: rise 0.16s ease-out; }
    @keyframes rise { from { opacity: 0; transform: translateY(8px) scale(0.985); } }
  }
</style>
