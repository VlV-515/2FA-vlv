<script lang="ts">
  interface Props {
    label: string;
    on: boolean;
    hint?: string;
    error?: string;
    keys?: string;
    /** Returns whether the change worked. */
    onchange: (on: boolean) => Promise<boolean>;
  }
  const { label, on, hint, error, keys, onchange }: Props = $props();

  async function change(input: HTMLInputElement) {
    if (!(await onchange(input.checked))) input.checked = on;
  }
</script>

<label class="line">
  <span>
    {label}{#if keys}<kbd>{keys}</kbd>{/if}
    {#if hint}<span class="hint">{hint}</span>{/if}
    {#if error}<span class="hint error" role="alert">{error}</span>{/if}
  </span>
  <input type="checkbox" role="switch" checked={on} onchange={(event) => void change(event.currentTarget)} />
</label>

<style>
  .hint { display: block; }
  .error { color: var(--danger); }
  kbd { margin-left: 8px; padding: 1px 6px; border: 1px solid var(--line); border-radius: 5px; background: var(--bg); font: inherit; font-size: 12px; letter-spacing: 0.06em; }
  input {
    appearance: none;
    flex: none;
    width: 36px;
    height: 21px;
    margin: 0;
    border-radius: 11px;
    background: var(--raised);
    box-shadow: inset 0 0 0 1px var(--muted);
  }
  input::before {
    content: '';
    display: block;
    width: 13px;
    height: 13px;
    margin: 4px;
    border-radius: 50%;
    background: var(--muted);
  }
  input:checked { background: var(--accent); box-shadow: none; }
  input:checked::before { background: var(--on-accent); transform: translateX(15px); }
  @media (prefers-reduced-motion: no-preference) {
    input { transition: background-color 0.15s; }
    input::before { transition: transform 0.15s ease-out; }
  }
</style>
