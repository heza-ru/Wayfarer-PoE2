<script lang="ts">
  import { call, engine } from "../lib/api";
  import Changes from "../lib/Changes.svelte";
  import { found, isCurrent } from "../lib/found.svelte";
  import Panel from "../lib/Panel.svelte";
  import { itemPicture } from "../lib/pictures.svelte";
  import { app, edit, notify, reason, run } from "../lib/state.svelte";
  import { amount } from "../lib/text";

  type Aim = "balanced" | "defence" | "damage";
  let aim = $state<Aim>("balanced");
  let budget = $state<number | null>(null);
  let currency = $state("exalted");

  const gear = $derived(found.gear?.reply);
  // These name gems by their place in the build, so they only fit the build they were made for
  const supports = $derived(isCurrent(found.supports) ? found.supports?.reply : null);
  const jewels = $derived(found.jewels?.reply);

  const findGear = () => run("Designing better gear", async () => (found.gear = { reply: await engine("optimise_gear", { preset: aim, slots: [] }), build: app.build }));

  const findSupports = () =>
    run("Trying support gems", async () => {
      const reply = await engine("optimise_skills", { metric: "CombinedDPS", preserveUtility: true, keepSustainable: true, respectAttributes: true, topK: 4 });
      found.supports = { reply, build: app.build };
    });

  const findJewels = () => run("Trying every unique jewel", async () => (found.jewels = { reply: await engine("suggest_unique_jewels", { preset: aim, sockets: [], names: [], limit: 8 }), build: app.build }));

  const shop = (proposal: any) =>
    run("Preparing the trade search", async () => {
      const { leagues } = await call("leagues");
      const link = await engine("weighted_trade_link", {
        item_text: proposal.raw,
        slot: proposal.slot,
        league: leagues[0],
        max_price: budget || undefined,
        currency: budget ? currency : undefined,
      });
      await call("browse", { url: link.tradeUrl });
    });

  async function copy(proposal: any) {
    try {
      await navigator.clipboard.writeText(proposal.raw);
      notify("Item text copied");
    } catch (e) {
      notify(reason(e), true);
    }
  }

  async function useSupports() {
    const swaps = supports.swaps.filter((s: any) => s.to).map((s: any) => ({ groupIndex: s.groupIndex, gemIndex: s.gemIndex, gemId: s.to.gemId, level: s.to.level }));
    await edit("Use suggested supports", "apply_skill_swaps", { swaps });
  }

  async function tryItem(proposal: any) {
    if (await edit(`Try ${proposal.base ?? "item"} in ${proposal.slot}`, "equip_item_raw", { text: proposal.raw, slot: proposal.slot })) notify("Equipped as a test. Undo takes it off again.");
  }

  const text = (mod: any) => (typeof mod === "string" ? mod : (mod.text ?? mod.line ?? mod.lines?.join(", ") ?? mod.label ?? ""));
</script>

{#snippet old()}<p class="bad">Your build has changed since this was calculated. Search again for exact answers.</p>{/snippet}

<div class="board">
  <div class="top">
    <p>Each suggestion is calculated with your build, and nothing changes until you choose it.</p>
    <label>Aim for <select bind:value={aim}><option value="balanced">a balance</option><option value="defence">survival</option><option value="damage">damage</option></select></label>
  </div>

  <Panel title="Gear to look for">
    <div class="stack">
      <div class="row wrap">
        <button class="main" onclick={findGear}>Find better gear</button>
        <label>Most I'll pay <input type="number" min="1" bind:value={budget} placeholder="any" /></label>
        <select bind:value={currency} aria-label="Currency"><option value="exalted">Exalted Orbs</option><option value="divine">Divine Orbs</option><option value="chaos">Chaos Orbs</option></select>
      </div>
      {#if gear}
        {#if !isCurrent(found.gear)}{@render old()}{/if}
        {#if gear.proposals?.length}
          <details><summary>All of these together</summary><Changes before={gear.before} after={gear.after} /></details>
        {/if}
        <div class="cards">
          {#each gear.proposals ?? [] as p (p.slot)}
            {const picture = $derived(itemPicture(p.base ?? ""))}
            <article class="slab">
              {#if picture}<img src={picture} alt="" />{/if}
              <h3>{p.slot}: {p.base ?? ""}</h3>
              {#if p.baseReason}<p class="muted">{p.baseReason}</p>{/if}
              {#each p.mods ?? [] as mod, i (i)}<p class="mod">{text(mod)}</p>{/each}
              <div class="row wrap"><button onclick={() => shop(p)}>Trade site</button><button onclick={() => tryItem(p)}>Try it</button><button class="quiet" onclick={() => copy(p)}>Copy</button></div>
            </article>
          {:else}
            <p>Nothing better found for the slots that can change. Unique items are left alone.</p>
          {/each}
        </div>
      {/if}
    </div>
  </Panel>

  <Panel title="Support gems">
    <div class="stack">
      <div><button class="main" onclick={findSupports}>Find better supports</button></div>
      {#if supports}
        {#each supports.swaps ?? [] as s, i (i)}
          <div>
            <p><b>{s.groupLabel}</b>: {s.fromName ?? "empty socket"} → <b class="good">{s.to.name}</b> <span class="good">+{amount(s.to.metricPct)}% damage</span></p>
            {#if s.to.description}<p class="muted">{s.to.description}</p>{/if}
            {#if s.utilityWarning}<p class="bad">{s.utilityWarning}</p>{/if}
          </div>
        {/each}
        {#if supports.swaps?.length}<div><button onclick={useSupports}>Use these</button></div>{:else}<p>Your supports are already the best the character can use.</p>{/if}
        {#each supports.skipped ?? [] as s, i (i)}<p class="muted">{s.label}: {s.reason}.</p>{/each}
      {/if}
    </div>
  </Panel>

  <Panel title="Unique jewels">
    <div class="stack">
      <div><button class="main" onclick={findJewels}>Rank unique jewels</button></div>
      {#if jewels}
        {#if !isCurrent(found.jewels)}{@render old()}{/if}
        {#if jewels.summary}<p>{jewels.summary}</p>{/if}
        <div class="cards">
          {#each jewels.suggestions ?? [] as j, i (i)}
            {const picture = $derived(itemPicture(j.name))}
            <article class="slab">{#if picture}<img src={picture} alt="" />{/if}<h3>{j.name}</h3>{#each j.mods ?? [] as mod, m (m)}<p class="mod">{text(mod)}</p>{/each}</article>
          {/each}
        </div>
      {/if}
    </div>
  </Panel>
</div>

<style>
  .board { grid-template: auto minmax(0, 1fr) minmax(0, 1fr) / minmax(0, 2fr) minmax(0, 1fr); }
  .board > .top { grid-column: 1 / -1; }
  .board > :global(section:nth-child(2)) { grid-row: span 2; }
  .top { display: flex; justify-content: space-between; align-items: center; gap: 0.4rem 1rem; flex-wrap: wrap; padding: 0.2rem 0.4rem 0; }
  .cards { display: grid; grid-template-columns: repeat(auto-fill, minmax(250px, 1fr)); gap: 0.7rem; }
  article { display: flex; flex-direction: column; gap: 0.3rem; }
  article img { align-self: center; height: 110px; max-width: 100%; object-fit: contain; filter: drop-shadow(0 3px 5px #000); }
  article .row { margin-top: auto; padding-top: 0.5rem; }
  input { width: 6rem; }
  details { max-width: 480px; }
</style>
