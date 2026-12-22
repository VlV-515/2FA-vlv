<script lang="ts">
  import { app, role } from './lib/app.svelte';
  import Accounts from './components/Accounts.svelte';
  import Locked from './components/Locked.svelte';
  import Notice from './components/Notice.svelte';
  import Problem from './components/Problem.svelte';
  import Settings from './components/Settings.svelte';
</script>

{#if app.state}
  {#if app.state.locked}
    <Locked failed={app.state.unlockFailed} />
  {:else if role === 'settings'}
    <Settings state={app.state} />
  {:else if app.state.problem && app.state.problem !== 'keptInFile'}
    <Problem problem={app.state.problem} />
  {:else}
    <Accounts state={app.state} />
  {/if}
  {#if app.notice}<Notice {...app.notice} />{/if}
{/if}
