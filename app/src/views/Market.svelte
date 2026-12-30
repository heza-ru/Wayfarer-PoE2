<script lang="ts">
  import { onMount } from "svelte";
  import { call } from "../lib/api";
  import Panel from "../lib/Panel.svelte";
  import { itemPicture, skillPicture } from "../lib/pictures.svelte";
  import { reason } from "../lib/state.svelte";
  import { amount } from "../lib/text";

  let leagues = $state<string[]>([]);
  let league = $state("");
  let query = $state("");
  let prices = $state.raw<any>(null);
  let castles = $state.raw<any>(null);

  const shown = $derived((prices?.prices ?? []).filter((p: any) => p.name.toLowerCase().includes(query.toLowerCase())));
  const divine = $derived(prices?.prices.find((p: any) => p.name === "Divine Orb")?.price);
  const factions = $derived(Object.entries(Object.groupBy((castles?.castles ?? []) as any[], (c) => c.faction ?? "Unclaimed")).map(([name, list]) => [name, list!.length] as const));

  const MOST = 150;
  let asking = $state(true);
  let problem = $state("");
  let turn = 0;

  /** Only the last league asked for is shown, however long the others take. */
  async function loadPrices() {
    const mine = ++turn;
    [asking, problem, prices, castles] = [true, "", null, null];
    try {
      if (!leagues.length) {
        leagues = (await call("leagues")).leagues;
        league = leagues[0];
      }
      const reply = await call("prices", { league });
      if (mine !== turn) return;
      [asking, prices] = [false, reply];
      // Only some leagues have castles
      const held = await call("castles", { league }).catch(() => null);
      if (mine === turn) castles = held;
    } catch (e) {
      if (mine === turn) [asking, problem] = [false, reason(e)];
    }
  }

  onMount(loadPrices);
</script>

<div class="board">
  <Panel title="Currency prices">
    <div class="row wrap filters">
      <select bind:value={league} onchange={loadPrices} aria-label="League">{#each leagues as name (name)}<option>{name}</option>{/each}</select>
      <input bind:value={query} placeholder="Find a currency" aria-label="Find a currency" />
      {#if asking}<span role="status">Reading the Currency Exchange…</span>{/if}
      {#if prices}<span class="muted">Averages for the hour from {new Date(prices.hour_unix * 1000).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}, from the in-game Currency Exchange</span>{/if}
    </div>
    {#if problem}<div class="stack"><p class="bad" role="alert">{problem}</p><div><button onclick={loadPrices}>Try again</button></div></div>{/if}
    {#if shown.length}
    <table>
      <thead><tr><th>Currency</th><th class="n">Exalted Orbs</th><th class="n">Divine Orbs</th><th class="n">Traded</th></tr></thead>
      <tbody>
        {#each shown.slice(0, MOST) as p (p.id)}
          {const picture = $derived(itemPicture(p.name) ?? skillPicture(p.name) ?? p.icon)}
          <tr>
            <td>{#if picture}<img src={picture} alt="" loading="lazy" />{:else}<span class="blank"></span>{/if}{p.name}</td>
            <td class="n">{p.price < 0.01 ? "<0.01" : amount(p.price)}</td>
            <td class="n">{divine && p.price / divine >= 0.01 ? amount(p.price / divine) : ""}</td>
            <td class="n muted">{amount(p.traded)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    {/if}
    {#if shown.length > MOST}<p class="muted">These are the {MOST} most valuable of {shown.length}. Type a name above to find the others.</p>{/if}
    {#if prices && !shown.length}<p class="muted">Nothing by that name was traded in the last hour.</p>{/if}
  </Panel>

  {#if castles}
    <Panel title="Endgame castles" reading>
      <div class="row wrap factions">{#each factions as [name, count] (name)}<div><b>{count}</b><span>{name}</span></div>{/each}</div>
      <table>
        <thead><tr><th>Owner</th><th>Faction</th><th class="n">Strength</th></tr></thead>
        <tbody>
          {#each castles.castles as c (c.castle)}
            <tr><td>{c.owner ?? "Nobody"}{#if c.state.includes("UnderAttack")}{" "}<span class="bad">under attack</span>{/if}</td><td>{c.faction}</td><td class="n">{Math.round(c.strength * 100)}%</td></tr>
          {/each}
        </tbody>
      </table>
    </Panel>
  {/if}
</div>

<style>
  .board { grid-template-columns: minmax(0, 1.7fr) minmax(0, 1fr); }
  .board > :global(:only-child) { grid-column: 1 / -1; }
  .filters { margin-bottom: 0.8rem; }
  th { padding: 0 0.5rem 0.3rem; }
  td { padding: 0.2rem 0.5rem; }
  td img, .blank { display: inline-block; width: 34px; height: 34px; object-fit: contain; vertical-align: middle; margin-right: 0.6rem; }
  .n { text-align: right; font-variant-numeric: tabular-nums; padding-left: 1rem; }
  .factions { margin-bottom: 0.8rem; }
  .factions div { flex: 1; display: flex; flex-direction: column; align-items: center; background: #0007; padding: 0.4rem; }
  .factions b { font: 400 1.7rem var(--title); color: var(--gold-bright); }
</style>
