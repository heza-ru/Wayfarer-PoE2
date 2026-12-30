<script lang="ts">
  import { engine } from "../lib/api";
  import Panel from "../lib/Panel.svelte";
  import { app, edit, notify, reason, run, tree } from "../lib/state.svelte";
  import { amount } from "../lib/text";
  import TreeMap from "../lib/TreeMap.svelte";
  import type { TNode } from "../lib/tree/model";
  import type { WeaponSetMode } from "../lib/tree/types";

  const GOALS: [string, string][] = [
    ["CombinedDPS", "Damage"],
    ["TotalEHP", "Survival"],
    ["Life", "Life"],
    ["EnergyShield", "Energy shield"],
    ["Armour", "Armour"],
    ["Evasion", "Evasion"],
    ["Mana", "Mana"],
  ];
  const SHOWN = 30;
  const ATTRIBUTES = ["Strength", "Dexterity", "Intelligence"];

  let map: TreeMap;
  let query = $state("");
  let found = $state<any[]>([]);
  let goal = $state("CombinedDPS");
  let reach = $state(5);
  let advice = $state<any>(null);
  let mode = $state<WeaponSetMode>(0);
  let attribute = $state(3);

  const marked = $derived(new Set<number>(found.map((n) => n.id)));
  const t = $derived(tree.state);

  $effect(() => {
    const text = query.trim();
    if (text.length < 2) {
      found = [];
      return;
    }
    let wanted = true;
    const timer = setTimeout(() => {
      engine("search_tree", { query: text, limit: 1000 }).then((reply) => wanted && (found = reply.nodes), (e) => notify(reason(e), true));
    }, 150);
    return () => {
      wanted = false;
      clearTimeout(timer);
    };
  });

  // Advice is only right for the tree it was worked out on
  $effect(() => {
    void tree.state;
    advice = null;
  });

  async function change(id: number, name: string, taken: boolean, weaponSet: number = 0) {
    if (taken) return edit(`Remove ${name}`, "dealloc_node", { id });
    try {
      // An attribute passive gets the attribute chosen in the panel
      await engine("set_attribute_choice", { attribute });
    } catch (e) {
      return void notify(reason(e), true);
    }
    return edit(`Take ${name}`, "alloc_node", { id, weaponSet: weaponSet || undefined });
  }

  const pick = (node: TNode, taken: boolean) => change(node.id, t?.overrides[String(node.id)]?.name ?? node.name, taken, mode);

  const suggest = () => run("Trying every passive in reach", async () => (advice = await engine("ai_suggest_passives", { stat: goal, max_points: reach, limit: 12 })));

  async function take(id: number, name: string) {
    if (await change(id, name, false)) await suggest();
  }
</script>

<div class="layout">
  <TreeMap bind:this={map} {marked} {mode} onpick={pick} />
  <aside>
    <Panel title="Passive skills">
      <div class="stack">
        <div class="row between"><span>Points used</span><b>{t?.passivePointsSpent ?? 0}</b></div>
        <div class="row between"><span>Ascendancy</span><b>{t?.ascendancyPointsUsed ?? 0} / {t?.ascendancyPointsAvailable ?? 8}</b></div>
        <label class="row between">Take passives for
          <select bind:value={mode}><option value={0}>both weapon sets</option><option value={1}>weapon set 1</option><option value={2}>weapon set 2</option></select>
        </label>
        <label class="row between">Attribute passives give
          <select bind:value={attribute}>{#each ATTRIBUTES as name, i (name)}<option value={i + 1}>{name}</option>{/each}</select>
        </label>
        <button onclick={() => map.overview()}>Show the whole tree</button>
      </div>
    </Panel>
    <Panel title="Find a passive">
      <input bind:value={query} placeholder="Name or effect, such as cast speed" aria-label="Find a passive" />
      {#if query.trim().length > 1}<p class="muted" role="status">{found.length} found and ringed on the tree{found.length > SHOWN ? `, the first ${SHOWN} are listed` : ""}</p>{/if}
      <div class="results">
        {#each found.slice(0, SHOWN) as node (node.id)}
          {const taken = $derived(!!t?.allocatedNodes.includes(node.id))}
          <div class="row found">
            <button class="link grow" title="Show it on the tree" onclick={() => (app.focusNode = node.id)}><b>{node.name}</b><span class="mod">{(node.stats ?? []).join(" · ")}</span></button>
            <button class="quiet" aria-label="{taken ? "Remove" : "Take"} {node.name}" onclick={() => change(node.id, node.name, taken, mode)}>{taken ? "Remove" : "Take"}</button>
          </div>
        {/each}
      </div>
    </Panel>
    <Panel title="Best next passives">
      <div class="stack">
        <div class="row wrap">
          <select class="grow" bind:value={goal} aria-label="Goal" onchange={() => (advice = null)}>{#each GOALS as [stat, name] (stat)}<option value={stat}>{name}</option>{/each}</select>
          <label class="row">within <input type="number" min="1" max="15" bind:value={reach} style="width: 3.6rem" /> points</label>
        </div>
        <button class="main" onclick={suggest}>Find the best passives</button>
        {#if advice}
          {#each advice.quest_rewards_not_in_build ?? [] as q (q.id)}
            <button class="link quest" onclick={() => take(q.id, q.name)}><b>{q.name}</b><span class="mod">{(q.stats ?? []).join(" · ")}</span><span class="muted">Free quest reward missing from this build. Choose it if you have it.</span></button>
          {/each}
          {#each advice.suggestions ?? [] as s (s.id)}
            <div class="advice">
              <button class="link" onclick={() => (app.focusNode = s.id)}><b>{s.name}</b><span class="mod">{(s.stats ?? []).join(" · ")}</span></button>
              <div class="row between"><span class="good">+{amount(s.gain_per_point_with_path)} per point</span><button onclick={() => take(s.id, s.name)}>Take, {s.points} {s.points === 1 ? "point" : "points"}</button></div>
            </div>
          {:else}
            <p class="muted">Nothing within reach improves this.</p>
          {/each}
        {/if}
      </div>
    </Panel>
  </aside>
</div>

<style>
  .layout { height: 100%; display: grid; grid-template-columns: minmax(0, 1fr) min(23.5rem, 46%); }
  aside { overflow: auto; padding: 0.4rem 0.5rem 1rem; display: flex; flex-direction: column; gap: 0.6rem; border-left: 1px solid #4b473c; }
  aside > :global(*) { flex-shrink: 0; }
  input:not([type="number"]) { width: 100%; }
  input + p { margin: 0.5rem 0; }
  .results { max-height: 30vh; overflow: auto; }
  .link { display: flex; flex-direction: column; padding: 0.3rem 0; width: 100%; }
  .link b { color: var(--gold-bright); font-weight: 400; font-family: var(--title); font-size: 1.05rem; }
  .found { border-top: 1px solid var(--line-dim); }
  .advice { border-top: 1px solid var(--line); padding-top: 0.3rem; }
  .quest { border-left: 3px solid var(--gold); padding-left: 0.6rem; }
</style>
