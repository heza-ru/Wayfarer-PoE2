<script lang="ts">
  import { engine } from "../lib/api";
  import Panel from "../lib/Panel.svelte";
  import { skillBanner, skillPicture } from "../lib/pictures.svelte";
  import { app, edit } from "../lib/state.svelte";
  import { pieces } from "../lib/text";

  let chosen = $state(app.skills?.mainSocketGroup ?? 1);
  let query = $state("");
  let gems = $state<any[]>([]);
  let total = $state(0);

  const groups = $derived<any[]>(app.skills?.socketGroups ?? []);
  const group = $derived(groups.find((g) => g.index === chosen) ?? groups[0]);

  $effect(() => {
    const index = group?.index;
    const text = query;
    if (!index || group.source) {
      gems = [];
      return;
    }
    let wanted = true;
    const timer = setTimeout(async () => {
      const reply = await engine("gem_search", { query: text, groupIndex: index, limit: 40, validOnly: true }).catch(() => ({ gems: [], total: 0 }));
      if (!wanted) return;
      gems = reply.gems;
      total = reply.total;
    }, 150);
    return () => {
      wanted = false;
      clearTimeout(timer);
    };
  });

  /** Where the sockets are on the stone, in percent of its width */
  const CLOSED = [22.6, 31.6, 39.8, 47.9, 56.1, 64.4];
  const OPEN = [12.8, 29.4, 43.5, 57.6, 71.9, 86.1];
  const COLOURS: Record<string, string> = { R: "red", G: "green", B: "blue" };

  /** The skill first, then its supports, as the game shows them */
  function sockets(g: any): any[] {
    const main = g.gems.find((gem: any) => !gem.support);
    return [main, ...g.gems.filter((gem: any) => gem !== main)].slice(0, 6);
  }
  const main = $derived(group && sockets(group)[0]);
  const banner = $derived(main && skillBanner(main.name));

  const nameOf = (g: any) => g.label || g.displayLabel || "Empty group";

  async function addGroup() {
    if (await edit("Add skill group", "add_socket_group")) chosen = groups.length;
  }

  const setGem = (gem: any, change: object) => edit(`Change ${gem.name}`, "set_gem", { groupIndex: group.index, gemIndex: gem.index, ...change });

  /** Keeps the number within its limits, and puts the old one back when it is refused. */
  async function setNumber(field: HTMLInputElement, gem: any, key: "level" | "quality") {
    const value = Math.min(Number(field.max), Math.max(Number(field.min), Math.round(field.valueAsNumber)));
    const done = !Number.isNaN(value) && (await setGem(gem, { [key]: value }));
    field.value = String(done ? value : gem[key]);
  }

  async function setUse(field: HTMLInputElement, gem: any) {
    if (!(await setGem(gem, { enabled: field.checked }))) field.checked = gem.enabled;
  }
</script>

{#snippet icon(gem: any)}
  {const picture = $derived(skillPicture(gem.name))}
  <span class={["icon", gem.support && "round"]}>{#if picture}<img src={picture} alt="" loading="lazy" />{/if}</span>
{/snippet}

<div class="board">
  <Panel title="Skills">
    <div class="rows">
    {#each groups as g (g.index)}
      {const open = $derived(g === group)}
      <button class={["skill", { open, off: !g.enabled, item: g.grantedBy }]} aria-pressed={open} onclick={() => (chosen = g.index)}>
        <span class={["name", g.isMainSkill && "chief"]}>{nameOf(g)}</span>
        {#if open}<span class="level">{g.isMainSkill ? "Main skill" : `Level ${sockets(g)[0]?.level ?? "-"}`}</span>{/if}
        {#if g.grantedBy}<i class={["origin", g.grantedBy.kind === "item" ? "gear" : "passive"]}><span class="unseen">, from {g.grantedBy.kind === "item" ? "an item" : "a passive"}</span></i>{/if}
        {#each sockets(g) as gem, i (i)}
          {#if gem}
            {const picture = $derived(skillPicture(gem.name))}
            <span class={["socket", i ? (COLOURS[gem.socketColour] ?? "white") : "first", !gem.enabled && "off"]} style:left="{(open ? OPEN : CLOSED)[i]}%">
              {#if picture}<img src={picture} alt="" />{/if}
            </span>
          {/if}
        {/each}
      </button>
    {/each}
    </div>
    <button class="add" onclick={addGroup}>Add a skill group</button>
  </Panel>

  {#if group}
    <Panel title={nameOf(group)}>
      <div class="stack">
        <div class={["row wrap", banner && "head"]}>
          {#if banner}<img class="banner" src={banner} alt="" />{/if}
          <button class="main" disabled={group.isMainSkill} onclick={() => edit(`Make ${nameOf(group)} the main skill`, "set_main_skill", { index: group.index })}>{group.isMainSkill ? "Main skill" : "Use for damage numbers"}</button>
          <button onclick={() => edit(`${group.enabled ? "Turn off" : "Turn on"} ${nameOf(group)}`, "set_socket_group", { index: group.index, enabled: !group.enabled })}>{group.enabled ? "Turn off" : "Turn on"}</button>
          {#if !group.source}<button onclick={() => edit(`Delete ${nameOf(group)}`, "remove_socket_group", { index: group.index })}>Delete</button>{/if}
        </div>
        {#each group.gems as gem (gem.index)}
          <div class={["gem", !gem.enabled && "off"]}>
            {@render icon(gem)}
            <div class="title">
              <b>{gem.name || gem.nameSpec}</b>
              {#if gem.errMsg}<p class="bad">{#each pieces(gem.errMsg) as p, i (i)}{p.text}{/each}</p>{/if}
            </div>
            {#if gem.granted}
              <span class="muted">Level {gem.level}, {gem.granted.replace(", not a gem", "")}</span>
            {:else}
              <div class="row use">
              <input type="checkbox" checked={gem.enabled} aria-label="Use {gem.name}" title="Use this gem" onchange={(e) => setUse(e.currentTarget, gem)} />
              <button class="quiet" aria-label="Remove {gem.name}" onclick={() => edit(`Remove ${gem.name}`, "remove_gem", { groupIndex: group.index, gemIndex: gem.index })}>Remove</button>
              </div>
              <div class="row numbers">
              <label>Level <input type="number" min="1" max="40" value={gem.level} onchange={(e) => setNumber(e.currentTarget, gem, "level")} /></label>
              <label>Quality <input type="number" min="0" max="40" value={gem.quality} onchange={(e) => setNumber(e.currentTarget, gem, "quality")} /></label>
              </div>
            {/if}
          </div>
        {:else}
          <p class="muted">Choose a skill gem below to begin.</p>
        {/each}
        {#if group.source}<p class="muted">This skill comes from an item or passive, so it takes no support gems here.</p>{/if}
      </div>
    </Panel>

    <Panel title="Add a gem">
      {#if group.source}
        <p class="muted">Select one of your own skill groups to add gems.</p>
      {:else}
        <input class="find" bind:value={query} placeholder="Search {total} gems that fit" aria-label="Find a gem" />
        <div class="list">
          {#each gems as gem (gem.gemId)}
            <button class="offer entry" onclick={() => edit(`Add ${gem.name}`, "add_gem", { groupIndex: group.index, gemId: gem.gemId })}>
              {@render icon(gem)}<span class="words"><b>{gem.name}</b> <span class="muted">{[gem.support ? "Support" : gem.gemType, gem.tags].filter(Boolean).join(" · ")}</span></span>
            </button>
          {:else}
            <p class="muted">No gem matches.</p>
          {/each}
        </div>
      {/if}
    </Panel>
  {/if}
</div>

<style>
  .board { grid-template-columns: minmax(0, 1.3fr) minmax(0, 1.05fr) minmax(0, 0.8fr); }
  .rows { display: flex; flex-direction: column; gap: 4px; }
  .add { margin-top: 0.7rem; }
  .skill { position: relative; width: 100%; aspect-ratio: 1134 / 106; min-height: 0; flex: none; padding: 0; border: 0; border-image: none; container-type: inline-size; background: url("../assets/ui/row.webp") center / 100% 100%; }
  .skill.item { background-image: url("../assets/ui/row-item.webp"); }
  .skill.open { aspect-ratio: 1134 / 258; background-image: url("../assets/ui/row-open.webp"); }
  .skill.open.item { background-image: url("../assets/ui/row-item-open.webp"); }
  .skill:hover { filter: brightness(1.18); }
  .skill > * { position: absolute; translate: -50% -50%; }
  .name { left: 79.7%; top: 50%; width: 21%; font-size: clamp(0.72rem, 2.35cqw, 1.05rem); line-height: 1.05; }
  .open .name { left: 42%; top: 21%; width: 48%; text-align: left; font-size: clamp(1rem, 3.7cqw, 1.5rem); }
  .chief { color: #ffc56b; }
  .level { left: 79.7%; top: 21%; font-size: clamp(0.8rem, 2.6cqw, 1.1rem); }
  .origin { left: 12.7%; top: 50%; width: 6%; aspect-ratio: 1; background: center / contain; }
  .open .origin { top: 21%; }
  .origin.gear { background-image: url("../assets/ui/from-item.webp"); }
  .origin.passive { background-image: url("../assets/ui/from-passive.webp"); }
  .socket { top: 50%; width: 6.8%; aspect-ratio: 1; background: center / 100% 100%; }
  .socket img { position: absolute; inset: 15%; width: 70%; height: 70%; border-radius: 50%; }
  .socket::after { content: ""; position: absolute; inset: 0; background: center / 100% 100%; }
  .socket.first { width: 9%; background-image: url("../assets/ui/socket-skill.webp"); }
  .open .socket { top: 70%; width: 10%; }
  .open .socket.first { width: 13%; }
  .red::after { background-image: url("../assets/ui/socket-red.webp"); }
  .green::after { background-image: url("../assets/ui/socket-green.webp"); }
  .blue::after { background-image: url("../assets/ui/socket-blue.webp"); }
  .white::after { background-image: url("../assets/ui/socket-white.webp"); }
  .off { opacity: 0.45; }
  .head { position: relative; min-height: 120px; align-content: flex-end; }
  .head > button { position: relative; }
  .banner { position: absolute; right: -6px; top: -14px; height: 140px; max-width: 100%; object-fit: cover; object-position: right; pointer-events: none; mask: linear-gradient(90deg, #0000, #000 40%, #000 90%, #0000); }
  .list { display: flex; flex-direction: column; gap: 0.3rem; }
  .gem { display: grid; grid-template-columns: 40px minmax(0, 1fr) auto; gap: 0.2rem 0.8rem; align-items: center; padding: 0.4rem 0.6rem; background: linear-gradient(#24211b, #12110f); border: 1px solid #000; box-shadow: inset 0 0 0 1px #4b432f80; }
  .gem b, .offer b { font: 400 1.12rem var(--title); color: var(--gold-bright); }
  .gem .icon { grid-row: span 2; }
  .gem .numbers, .gem > .muted { grid-column: 2 / -1; }
  .gem .row { flex-wrap: wrap; gap: 0.2rem 0.6rem; }
  .use { justify-content: flex-end; }
  .gem label { white-space: nowrap; }
  .gem input[type="number"] { width: 3.4rem; }
  .gem button { padding: 0; }
  .icon { flex: none; width: 40px; height: 40px; }
  .icon img { display: block; width: 100%; height: 100%; border: 1px solid #000; outline: 1px solid #6e5f3f; }
  .icon.round img { border: 0; outline: 0; }
  .offer { flex: none; display: flex; gap: 0.7rem; align-items: center; padding: 0.2rem 0.6rem; }
  .words { min-width: 0; line-height: 1.2; }
  .words > * { display: block; }
  .offer .muted { font: 0.92rem var(--body); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .find { width: 100%; margin-bottom: 0.7rem; }
</style>
