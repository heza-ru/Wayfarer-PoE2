<script lang="ts">
  import { onMount } from "svelte";
  import { call } from "../lib/api";
  import Drop from "../lib/Drop.svelte";
  import { addRule, buildClasses, isChanged, loadFilters, loot, newFilter, openFilter, saveFilter, type Rule } from "../lib/loot.svelte";
  import Panel from "../lib/Panel.svelte";
  import { app, notify, reason } from "../lib/state.svelte";

  const LEVELS = [
    ["Soft", "Hides almost nothing. For a fresh start in a new league."],
    ["Regular", "Hides only clear junk. Good for the campaign."],
    ["Semi-strict", "NeverSink's advice for most players, from the campaign into maps."],
    ["Strict", "For maps, once your gear is in order. Not for levelling."],
    ["Very strict", "Fast mapping. Hides a lot of ordinary currency and gear."],
    ["Uber strict", "Only for rich characters who pick up very little."],
    ["Uber plus strict", "Hides nearly everything except real value."],
  ];
  const AREAS: [string, number][] = [["Campaign", 30], ["First maps", 66], ["Late maps", 80]];
  const RARITIES = ["Normal", "Magic", "Rare", "Unique"];
  const FILTERBLADE = "https://www.filterblade.xyz/?game=Poe2";

  let known = $state.raw<{ items: { name: string; class: string | null }[]; classes: string[] }>({ items: [], classes: [] });
  let shown = $state.raw<{ drops: any[]; left_out: string[] }>({ drops: [], left_out: [] });
  let area = $state(80);
  let query = $state("");
  /** The rule being changed; new choices from the search go into it */
  let current = $state<number | null>(null);
  let finder: HTMLInputElement;
  /** Why there is no preview */
  let problem = $state("");
  let tries = $state(0);

  const recipe = $derived(loot.recipe);
  const base = $derived(JSON.stringify(recipe.base));
  const ours = $derived(loot.filters.filter((f) => f.ours));
  const others = $derived(loot.filters.filter((f) => !f.ours));
  const inUse = $derived(loot.filters.find((f) => f.in_use));
  const outdated = $derived(recipe.base.kind === "neversink" && recipe.version && loot.release && recipe.version !== loot.release.version);
  const hits = $derived.by(() => {
    const text = query.trim().toLowerCase();
    if (text.length < 2) return [];
    const found = [...known.classes.map((name) => ({ name, class: null, whole: true })), ...known.items.map((item) => ({ ...item, whole: false }))].filter((hit) => hit.name.toLowerCase().includes(text));
    return found.sort((a, b) => Number(b.name.toLowerCase().startsWith(text)) - Number(a.name.toLowerCase().startsWith(text))).slice(0, 12);
  });

  onMount(loadFilters);

  $effect(() => {
    const wanted = JSON.parse(base);
    void tries;
    let current = true;
    const timer = setTimeout(() => call("filter_names", { base: wanted }).then((names) => current && (known = names), () => {}), 150);
    return () => {
      current = false;
      clearTimeout(timer);
    };
  });

  $effect(() => {
    const text = JSON.stringify(recipe);
    const level = area;
    localStorage.setItem("loot-draft", text);
    void tries;
    let current = true;
    const timer = setTimeout(() => {
      call("filter_preview", { recipe: JSON.parse(text), area: level }).then(
        (result) => current && ([shown, problem] = [result, ""]),
        (e) => current && ([shown, problem] = [{ drops: [], left_out: [] }, reason(e)]),
      );
    }, 80);
    return () => {
      current = false;
      clearTimeout(timer);
    };
  });

  function pick(hit: { name: string; whole: boolean }) {
    const list = hit.whole ? "classes" : "items";
    const rule = current === null ? undefined : recipe.rules[current];
    if (!rule) {
      addRule({ [list]: [hit.name] });
      current = 0;
    } else if (!rule[list].includes(hit.name)) rule[list].push(hit.name);
    query = "";
  }

  function wearRule() {
    const classes = buildClasses(known.classes);
    if (!classes.length) return notify("The open build wears nothing this filter knows.", true);
    addRule({ classes, rarity: ["Rare"], look: "gear", beam: false, sound: 0 });
    current = 0;
  }

  function remove(i: number) {
    recipe.rules.splice(i, 1);
    current = null;
    // Its button is gone, and the keyboard would start again at the top of the app
    finder.focus();
  }

  function raise(i: number) {
    recipe.rules.splice(i - 1, 0, ...recipe.rules.splice(i, 1));
    current = i - 1;
  }

  function choose(rule: Rule, look: string) {
    rule.look = look;
    rule.sound = loot.looks.find((l) => l.id === look)?.sound ?? 0;
  }

  const flip = (list: string[], value: string) => (list.includes(value) ? list.filter((v) => v !== value) : [...list, value]);
  const title = (rule: Rule) => [...rule.classes, ...rule.items].join(", ") || "Nothing chosen yet";
  const browse = (url: string) => call("browse", { url }).catch((e) => notify(e.message, true));
</script>

<div class="board">
  <div class="column">
    <Panel title="Base filter">
      <div class="stack">
        <div class="two">
          <button class="chip" aria-pressed={recipe.base.kind === "neversink"} onclick={() => (recipe.base = { kind: "neversink", level: 2, style: "DEFAULT" })}>NeverSink</button>
          <button class="chip" aria-pressed={recipe.base.kind === "file"} disabled={!others.length} onclick={() => (recipe.base = { kind: "file", id: (others.find((f) => f.in_use) ?? others[0]).id })}>From my game</button>
        </div>
        {#if recipe.base.kind === "neversink"}
          <div class="row between"><h3>{LEVELS[recipe.base.level][0]}</h3><span class="muted">Strictness {recipe.base.level + 1} of {LEVELS.length}</span></div>
          <input type="range" min="0" max={LEVELS.length - 1} bind:value={recipe.base.level} aria-label="Strictness" aria-valuetext={LEVELS[recipe.base.level][0]} />
          <p class="about">{LEVELS[recipe.base.level][1]}</p>
          <label class="row between">Style
            <select bind:value={recipe.base.style}>
              {#each loot.styles as style (style)}<option value={style}>{style === "CUSTOMSOUNDS" ? "Custom sounds" : style === "DARKMODE" ? "Dark mode" : style[0] + style.slice(1).toLowerCase()}</option>{/each}
            </select>
          </label>
          {#if loot.release}
            <p class="muted">Version {loot.release.version}, {new Date(loot.release.published).toLocaleDateString()}{loot.release.offline ? ". GitHub could not be reached, so there may be a newer one." : ""}</p>
          {/if}
          {#if outdated}<p class="good">Your filter was saved with {recipe.version}. Save it again to update it.</p>{/if}
        {:else}
          {#each others as filter (filter.id)}
            <button class="entry" aria-pressed={recipe.base.kind === "file" && recipe.base.id === filter.id} onclick={() => (recipe.base = { kind: "file", id: filter.id })}>
              {filter.name}
              <small class="muted">{filter.synced ? "Synced from the website" : "File in the game's folder"}{filter.in_use ? ", in use now" : ""}</small>
            </button>
          {/each}
          <p class="muted">Your rules are added to a copy. The filter itself is not changed.</p>
        {/if}
      </div>
    </Panel>
    <Panel title="Made by NeverSink">
      <div class="stack">
        <p>These filters are NeverSink's work, shared under the MIT license. To change every colour and tier, use NeverSink's FilterBlade website, sync the filter to your Path of Exile account, then pick it above under "From my game".</p>
        <div class="row wrap">
          <button class="main" onclick={() => browse(FILTERBLADE)}>FilterBlade</button>
          <button onclick={() => browse("https://github.com/NeverSinkDev/NeverSink-Filter-for-PoE2")}>GitHub</button>
          <button onclick={() => browse("https://www.patreon.com/Neversink")}>Patreon</button>
        </div>
        <details><summary>License</summary><pre>{loot.license}</pre></details>
      </div>
    </Panel>
  </div>

  <Panel title="Your rules">
    <div class="stack">
      <div class="find">
        <input bind:this={finder} bind:value={query} placeholder={current === null ? "Item or class for a new rule" : "Add an item or class to this rule"} aria-label="Find an item or class" onkeydown={(e) => (e.key === "Enter" && hits[0] ? pick(hits[0]) : e.key === "Escape" && (query = ""))} />
        {#if hits.length}
          <div class="hits">
            {#each hits as hit (`${hit.whole} ${hit.name}`)}
              <button class="entry row between" onclick={() => pick(hit)}>{hit.name}<small class="muted">{hit.whole ? "Whole class" : (hit.class ?? "")}</small></button>
            {/each}
          </div>
        {:else if query.trim().length > 1}<p class="muted" role="status">This filter knows nothing by that name.</p>{/if}
      </div>
      <div class="row wrap">
        <button disabled={!app.build} title={app.build ? "" : "Open a build first"} onclick={wearRule}>Rare gear my build wears</button>
      </div>

      {#each recipe.rules as rule, i (rule)}
        <section class="slab stack">
          <div class="row">
            <button class="link grow name" aria-expanded={current === i} onclick={() => (current = current === i ? null : i)}><b>{rule.hide ? "Hide" : "Show"}</b> {title(rule)}</button>
            {#if current === i}<button class="quiet" onclick={() => (current = null)}>Done</button>{/if}
            {#if i > 0}<button class="quiet" title="Move up: the first rule that fits wins" onclick={() => raise(i)}>Up</button>{/if}
            <button class="quiet" onclick={() => remove(i)}>Remove</button>
          </div>
          {#if current === i}
            <div class="row wrap">
              {#each ["classes", "items"] as const as list (list)}
                {#each rule[list] as name (name)}<button class="chip" title="Remove {name}" onclick={() => (rule[list] = rule[list].filter((n) => n !== name))}>{name} ×</button>{/each}
              {/each}
            </div>
            <div class="two">
              <button class="chip" aria-pressed={!rule.hide} onclick={() => (rule.hide = false)}>Show it</button>
              <button class="chip" aria-pressed={rule.hide} onclick={() => (rule.hide = true)}>Hide it</button>
            </div>
            <div class="row wrap" role="group" aria-label="Rarity">
              {#each RARITIES as rarity (rarity)}<button class="chip {rarity.toLowerCase()}" aria-pressed={rule.rarity.includes(rarity)} onclick={() => (rule.rarity = flip(rule.rarity, rarity))}>{rarity}</button>{/each}
              {#if !rule.rarity.length}<span class="muted">Any rarity</span>{/if}
            </div>
            <div class="two numbers">
              <label>Item level from <input type="number" min="0" max="100" value={rule.min_level} onchange={(e) => (rule.min_level = Math.max(0, Math.round(e.currentTarget.valueAsNumber || 0)))} /></label>
              <label>Stack from <input type="number" min="0" max="50000" value={rule.min_stack} onchange={(e) => (rule.min_stack = Math.max(0, Math.round(e.currentTarget.valueAsNumber || 0)))} /></label>
            </div>
            {#if !rule.hide}
              <div class="looks" role="group" aria-label="Look">
                {#each loot.looks as look (look.id)}
                  <button class="chip" aria-pressed={rule.look === look.id} onclick={() => choose(rule, look.id)}><Drop name={look.name} size={34} text={look.text} border={look.border} background={look.background} /></button>
                {/each}
              </div>
              <div class="row wrap">
                <label>Sound
                  <select bind:value={rule.sound}><option value={0}>None</option>{#each { length: 16 } as _, n (n)}<option value={n + 1}>{n + 1}</option>{/each}</select>
                </label>
                <label class="row"><input type="checkbox" bind:checked={rule.beam} /> Beam</label>
                <label class="row"><input type="checkbox" bind:checked={rule.icon} /> Map icon</label>
              </div>
            {/if}
          {/if}
        </section>
      {:else}
        <p class="muted">No rules yet. NeverSink's filter works well without any. Find an item above to always show it, give it another look, or hide it.</p>
      {/each}

      <h3>For the whole filter</h3>
      <label class="row between">Hide gold piles smaller than <input type="number" min="0" max="50000" step="50" value={recipe.min_gold} onchange={(e) => (recipe.min_gold = Math.max(0, Math.round(e.currentTarget.valueAsNumber || 0)))} /></label>
      <label class="row between">Volume of the base's sounds <span class="row"><input type="range" min="0" max="100" step="5" bind:value={recipe.volume} /><span class="percent">{recipe.volume}%</span></span></label>
      {#if shown.left_out.length}<p class="bad">This base does not know {shown.left_out.join(", ")}, so it is left out.</p>{/if}
    </div>
  </Panel>

  <div class="column">
    <Panel title="On the ground">
      <div class="stack">
        <div class="three" role="group" aria-label="Area">
          {#each AREAS as [name, level] (name)}<button class="chip" aria-pressed={area === level} onclick={() => (area = level)}>{name}</button>{/each}
        </div>
        {#if problem}<p class="bad" role="alert">{problem}</p><div><button onclick={() => tries++}>Try again</button></div>{/if}
        {#if shown.drops.some((d) => d.mine && d.shown)}<p class="muted">Names in a dashed frame follow your rules.</p>{/if}
        <div class="ground">
          {#each shown.drops.filter((d) => d.shown) as drop (drop.name + drop.rarity)}<span class={{ mine: drop.mine }}><Drop {...drop} /></span>{/each}
        </div>
        {#if shown.drops.some((d) => !d.shown)}
          <h3>Hidden</h3>
          <p class="muted">{shown.drops.filter((d) => !d.shown).map((d) => (d.rarity === "Normal" ? d.name : `${d.name} (${d.rarity.toLowerCase()})`)).join(", ")}</p>
        {/if}
      </div>
    </Panel>
    <Panel title="Use it in the game">
      <div class="stack">
        {#if ours.length}
          <div class="row wrap">
            {#each ours as filter (filter.id)}<button class="chip" onclick={() => openFilter(filter.id)}>Open "{filter.name}"</button>{/each}
            <button class="quiet" onclick={newFilter}>Start over</button>
          </div>
        {/if}
        <form class="row" onsubmit={(e) => { e.preventDefault(); saveFilter(); }}>
          <input class="grow" bind:value={recipe.name} aria-label="Filter name" maxlength="60" />
          <button class="main" type="submit" disabled={!loot.found || !recipe.name.trim()}>Save to the game</button>
        </form>
        {#if isChanged()}
          {#if loot.opened}<p class="muted">Changed since it was saved.</p>{/if}
        {:else if loot.justSaved}
          <p class="good" role="status">"{loot.opened}" is saved. In the game: Escape, Options, Game, Filters. Choose it there, or reload it if it is already chosen.</p>
        {/if}
        {#if !loot.found}
          <p class="bad">The game's folder was not found at {loot.folder}. Start the game once so it makes the folder.</p>
        {/if}
        <div class="row between">
          <span class="muted">{inUse ? `In use now: ${inUse.name}` : "The game uses no filter now."}</span>
          <button class="quiet folder" disabled={!loot.found} onclick={() => call("filter_folder").catch((e) => notify(e.message, true))}>Open folder</button>
        </div>
      </div>
    </Panel>
  </div>
</div>

<style>
  .board { grid-template-columns: minmax(0, 1fr) minmax(0, 1.25fr) minmax(0, 1.15fr); }
  .column > :global(:first-child) { flex: 1 1 0; min-height: 0; }
  .column > :global(:last-child) { flex: none; max-height: 62%; }
  @container screen (max-width: 62rem) or (max-height: 27rem) { .column > :global(*) { flex: none !important; max-height: none !important; } }
  .two { display: grid; grid-template-columns: 1fr 1fr; gap: 0.5rem; }
  .three { display: grid; grid-template-columns: repeat(3, 1fr); gap: 0.5rem; }
  .two .chip, .three .chip { text-align: center; }
  /* Room for the longest text, so the panel stays still */
  .about { min-height: 2.85em; }
  .entry small { display: block; font: 0.88rem var(--body); }
  .find { position: relative; }
  .find input { width: 100%; }
  .hits { position: absolute; z-index: 5; inset: 100% 0 auto; max-height: 20rem; overflow: auto; background: var(--slate); box-shadow: 0 8px 24px #000; }
  .hits .entry { width: 100%; }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .looks { display: grid; grid-template-columns: repeat(auto-fill, minmax(7.5rem, 1fr)); gap: 0.4rem; }
  .looks .chip { text-align: center; padding: 0.35rem 0.2rem; }
  .chip.magic { color: var(--magic); }
  .chip.rare { color: var(--rare); }
  .chip.unique { color: var(--unique); }
  input[type="number"] { width: 5.5rem; }
  .numbers label { display: flex; flex-direction: column; gap: 0.2rem; }
  .numbers input { width: 100%; }
  .folder { white-space: nowrap; padding-right: 0; }
  .percent { width: 3rem; text-align: right; font-variant-numeric: tabular-nums; }
  .ground { display: flex; flex-wrap: wrap; justify-content: center; align-items: center; gap: 0.55rem 0.7rem; padding: 1rem 0.5rem; background: radial-gradient(#2c2923, #100f0d); box-shadow: inset 0 0 30px #000; }
  .mine { outline: 1px dashed var(--gold); outline-offset: 3px; }
  pre { white-space: pre-wrap; font: 0.85rem/1.4 var(--body); color: var(--muted); margin: 0.4rem 0 0; }
</style>
