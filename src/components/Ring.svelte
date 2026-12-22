<script lang="ts">
  import { t } from '../lib/app.svelte';
  import { clock } from '../lib/clock.svelte';
  import { urgency } from '../lib/logic';

  const { expires, period }: { expires: number; period: number } = $props();
  const left = $derived(Math.min(Math.max(Math.ceil(expires - clock.now), 0), period));
  const LENGTH = 2 * Math.PI * 12;
</script>

<span class={['ring', urgency(left)]} role="img" aria-label="{left} {t('secondsLeft')}">
  <svg viewBox="0 0 30 30" width="30" height="30" aria-hidden="true">
    <circle cx="15" cy="15" r="12" />
    <circle class="left" cx="15" cy="15" r="12" stroke-dasharray="{(left / period) * LENGTH} {LENGTH}" />
  </svg>
  <span aria-hidden="true">{left}</span>
</span>

<style>
  .ring { position: relative; flex: none; display: grid; place-items: center; width: 30px; height: 30px; color: var(--accent-ink); font-size: 10.5px; font-weight: 650; font-variant-numeric: tabular-nums; }
  svg { position: absolute; inset: 0; transform: rotate(-90deg); }
  circle { fill: none; stroke: var(--line); stroke-width: 3; }
  .left { stroke: var(--accent); stroke-linecap: round; }
  .calm { color: var(--muted); }
  .soon { color: var(--accent-ink); }
  .calm .left { stroke: var(--added); }
  .now { color: var(--danger); }
  .now .left { stroke: var(--danger); }
</style>
