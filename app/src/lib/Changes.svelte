<script lang="ts">
  import { amount, changes } from "./text";
  let { before, after }: { before: Record<string, any>; after: Record<string, any> } = $props();
  const rows = $derived(changes(before, after));
</script>

{#if rows.length}
  <ul>
    {#each rows as row (row.name)}
      <li>
        <span>{row.name}</span>
        <span>{amount(row.from)} → <b class={row.to > row.from ? "good" : "bad"}>{amount(row.to)}</b></span>
      </li>
    {/each}
  </ul>
{:else}
  <p class="muted">No change to the main numbers.</p>
{/if}

<style>
  ul { list-style: none; margin: 0; padding: 0; }
  li:nth-child(odd) { background: #0006; }
  li { display: flex; justify-content: space-between; gap: 1rem; padding: 0.15rem 0.5rem;  }
</style>
