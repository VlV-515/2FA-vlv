<script lang="ts" generics="T extends string">
  interface Props {
    name: string;
    label: string;
    value: T;
    options: { value: T; text: string }[];
    onselect: (value: T) => void;
  }
  const { name, label, value, options, onselect }: Props = $props();
</script>

<div class="segments" role="radiogroup" aria-label={label}>
  {#each options as option (option.value)}
    <label>
      <input type="radio" {name} value={option.value} checked={value === option.value} onchange={() => onselect(option.value)} />
      <span>{option.text}</span>
    </label>
  {/each}
</div>

<style>
  .segments { display: flex; gap: 2px; padding: 2px; border-radius: 9px; background: var(--bg); border: 1px solid var(--line); }
  label { position: relative; }
  input { position: absolute; inset: 0; margin: 0; opacity: 0; }
  span { display: block; padding: 4px 12px; border-radius: 6px; color: var(--muted); white-space: nowrap; }
  label:hover span { color: var(--ink); }
  input:checked + span { background: var(--raised); color: var(--ink); font-weight: 600; }
  input:focus-visible + span { outline: 2px solid var(--accent); }
</style>
