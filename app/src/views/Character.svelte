<script lang="ts">
  import { engine } from "../lib/api";
  import Changes from "../lib/Changes.svelte";
  import ItemCard from "../lib/ItemCard.svelte";
  import Panel from "../lib/Panel.svelte";
  import { itemPicture } from "../lib/pictures.svelte";
  import { app, edit, run } from "../lib/state.svelte";
  import { plain, pieces } from "../lib/text";

  /** Where each slot is on the inventory picture, in its own pixels: left, top, width, height */
  const PLACES: Record<string, [number, number, number, number]> = {
    "Weapon 1": [138, 67, 208, 418],
    Helmet: [551, 41, 208, 208],
    "Weapon 2": [964, 67, 208, 418],
    Amulet: [810, 252, 103, 102],
    "Ring 1": [397, 383, 103, 102],
    "Body Armour": [551, 278, 208, 313],
    "Ring 2": [810, 383, 103, 102],
    Gloves: [292, 514, 208, 208],
    Belt: [551, 619, 208, 103],
    Boots: [810, 514, 208, 208],
    "Flask 1": [363, 748, 110, 209],
    "Charm 1": [498, 801, 102, 104],
    "Charm 2": [604, 801, 102, 104],
    "Charm 3": [710, 801, 101, 104],
    "Flask 2": [837, 748, 110, 209],
  };
  const SPARE: Record<string, [number, number, number, number]> = { "Weapon 1": [32, 74, 81, 168], "Weapon 2": [1197, 74, 81, 168] };
  const WIDTH = 1310;
  const HEIGHT = 978;
  const PLACED = new Set([...Object.keys(PLACES), "Weapon 1 Swap", "Weapon 2 Swap"]);

  let selected = $state("Weapon 1");
  /** The weapon set in the large slots */
  let front = $state(1);
  let pointed = $state<{ item: any; x: number; y: number } | null>(null);
  let pasted = $state("");
  let preview = $state<any>(null);
  let explained = $state<{ stat: string; sections: any[] } | null>(null);

  // Both belong to the numbers from before a change
  $effect(() => {
    void app.sidebar;
    explained = null;
    preview = null;
  });

  const bySlot = $derived(new Map(app.equipment.equipped.map((item) => [item.slot, item])));
  const others = $derived(app.equipment.equipped.filter((item) => !PLACED.has(item.slot)));
  const chosen = $derived(bySlot.get(selected));
  const slots = $derived([...new Set([...PLACED, ...app.equipment.equipped.map((i) => i.slot), ...app.equipment.empty_slots])]);
  const rows = $derived((app.sidebar?.rows ?? []).filter((r: any) => r.lhs && r.rhs));

  const weapon = (slot: string, set: number) => (slot in SPARE && set === 2 ? `${slot} Swap` : slot);
  const cells = $derived([
    ...Object.entries(PLACES).map(([slot, place]) => ({ slot: weapon(slot, front), place })),
    ...Object.entries(SPARE).map(([slot, place]) => ({ slot: weapon(slot, 3 - front), place })),
  ]);
  const at = ([x, y, w, h]: number[]) => `left:${(x / WIDTH) * 100}%;top:${(y / HEIGHT) * 100}%;width:${(w / WIDTH) * 100}%;height:${(h / HEIGHT) * 100}%`;

  function pictureOf(slot: string): string | null {
    const item = app.items.find((i) => i.equippedSlot === slot);
    if (!item) return null;
    const id = item.raw.match(/^Unique ID: (\S+)/m)?.[1];
    return itemPicture(item.name, item.baseName) ?? app.icons[id] ?? null;
  }

  function point(e: PointerEvent, item: any) {
    const box = (e.currentTarget as HTMLElement).getBoundingClientRect();
    pointed = item && item.slot !== selected ? { item, x: box.right + 8, y: box.top } : null;
  }

  function select(slot: string) {
    pointed = null;
    selected = slot;
    preview = null;
  }

  const check = () =>
    run("Comparing", async () => {
      preview = await engine("preview_item", { text: pasted, slot: selected });
    });

  async function equip() {
    if (await edit(`Equip in ${selected}`, "equip_item_raw", { text: pasted, slot: selected })) {
      pasted = "";
      preview = null;
    }
  }

  async function explain(stat: string) {
    if (explained?.stat === stat) explained = null;
    else explained = (await run("Explaining", async () => ({ stat, sections: (await engine("stat_breakdown", { stat })).sections ?? [] }))) ?? null;
  }

  const delta = (side: "from" | "to") => Object.fromEntries(Object.entries<any>(preview?.delta ?? {}).map(([key, value]) => [key, value[side]]));
</script>

<div class="board">
  <div class="column">
    <div class="doll">
      {#each Object.entries(SPARE) as [slot, [x, y]] (slot)}
        <i class="mini" style={at([x - 12, y - 14, 105, 200])}></i>
        <div class="sets" style={at([PLACES[slot][0], 4, 208, 64])}>
          {#each [1, 2] as set (set)}<button class={["link", `set${set}`]} aria-label="Weapon set {set}" title="Show weapon set {set}" aria-pressed={front === set} onclick={() => (front = set)}></button>{/each}
        </div>
      {/each}
      {#each cells as { slot, place } (slot)}
        {let item = $derived(bySlot.get(slot))}
        {let picture = $derived(pictureOf(slot))}
        <button class={["slot link", item?.rarity.toLowerCase()]} style={at(place)} aria-pressed={selected === slot} aria-label={item ? `${slot}: ${item.name}` : `${slot}, empty`} onclick={() => select(slot)} onpointerenter={(e) => point(e, item)} onpointerleave={() => (pointed = null)}>
          {#if picture}<img src={picture} alt="" />{:else if item}<span>{item.name.split(", ")[0]}</span>{/if}
        </button>
      {/each}
    </div>
    {#if others.length}
      <div class="row wrap others">
        {#each others as item (item.slot)}
          {let picture = $derived(pictureOf(item.slot))}
          <button class={["chip", item.rarity.toLowerCase()]} aria-pressed={selected === item.slot} title={item.slot} onclick={() => select(item.slot)}>{#if picture}<img src={picture} alt="" />{/if}{item.name.split(", ")[0]}</button>
        {/each}
      </div>
    {/if}
    <Panel title="What to fix first" reading>
      {#each app.findings as finding (finding.id)}
        <div class="finding {finding.severity}">
          <b>{finding.message[0].toUpperCase() + finding.message.slice(1)}</b>
          {#if finding.fix}<p class="muted">{finding.fix}</p>{/if}
        </div>
      {:else}
        <p class="good">No problems found.</p>
      {/each}
    </Panel>
  </div>

  <Panel title={selected}>
    <div class="stack">
      {#if chosen}
        {#key chosen}<ItemCard item={chosen} />{/key}
        <div><button onclick={() => edit(`Remove ${selected}`, "unequip_item", { slotName: selected, slot: selected })}>Unequip</button></div>
      {:else}
        <p class="muted">Nothing equipped here.</p>
      {/if}
      <details open={!chosen}>
        <summary>Try another item</summary>
        <div class="stack">
          <label>Slot <select bind:value={selected} onchange={() => (preview = null)}>{#each slots as slot (slot)}<option>{slot}</option>{/each}</select></label>
          <textarea rows="5" bind:value={pasted} oninput={() => (preview = null)} aria-label="Item text" placeholder="In the game, point at an item and press Ctrl+C, then paste it here"></textarea>
          <div class="row"><button disabled={!pasted.trim()} onclick={check}>Compare</button><button class="main" disabled={!pasted.trim()} onclick={equip}>Equip</button></div>
          {#if preview}
            <Changes before={delta("from")} after={delta("to")} />
            {#if preview.requirementsShort?.length}<p class="bad">You need {preview.requirementsShort.join(", ")}.</p>{/if}
          {/if}
        </div>
      </details>
    </div>
  </Panel>

  <Panel title="Stats">
    <p class="muted hint">Choose a number to see where it comes from.</p>
    <ul class="stats">
      {#each rows as row, i (i)}
        <li>
          <button class="link" disabled={!row.hasBreakdown} aria-expanded={row.hasBreakdown ? explained?.stat === (row.breakdown ?? row.stat) : undefined} onclick={() => explain(row.breakdown ?? row.stat)}>
            <span>{plain(row.lhs)}</span>
            <b>{#each pieces(row.rhs) as piece, j (j)}<span style:color={piece.color}>{piece.text}</span>{/each}</b>
          </button>
          {#if explained && explained.stat === (row.breakdown ?? row.stat)}
            <div class="why">
              {#each explained.sections as section, s (s)}
                {#if section.label}<h3>{plain(section.label)}</h3>{/if}
                {#each section.lines ?? [] as line, l (l)}<p>{plain(typeof line === "string" ? line : (line.text ?? ""))}</p>{/each}
                {#if section.rows?.length}
                  <table>
                    <tbody>{#each section.rows as r, x (x)}<tr>{#each section.cols as col (col.key)}<td>{plain(String(r[col.key] ?? ""))}</td>{/each}</tr>{/each}</tbody>
                  </table>
                {/if}
              {:else}
                <p class="muted">Path of Building has no breakdown for this one.</p>
              {/each}
            </div>
          {/if}
        </li>
      {/each}
    </ul>
  </Panel>
</div>

{#if pointed}
  <div class="pointed" style:left="max(0px, min({pointed.x}px, 100vw - 400px))" style:top="max(0px, min({pointed.y}px, 100vh - 420px))"><ItemCard item={pointed.item} /></div>
{/if}

<style>
  .board { grid-template-columns: minmax(0, 1.4fr) minmax(0, 1fr) minmax(0, 0.9fr); }
  .column { overflow: auto; }
  .column > :global(section) { flex: 1 0 200px; }
  .others { flex: none; }
  .doll { position: relative; flex: none; align-self: center; width: min(100%, 100vh * 0.78); margin-top: 17px; aspect-ratio: 1310 / 978; background: url("../assets/ui/inventory.webp") center / 100% 100%; }
  .doll > * { position: absolute; }
  .mini { background: url("../assets/ui/weapon-mini.webp") center / 100% 100%; }
  .sets { display: flex; justify-content: center; }
  .sets button { width: 38%; background-size: 100% 100%; }
  .set1 { background-image: url("../assets/ui/swap-1-off.webp"); }
  .set2 { background-image: url("../assets/ui/swap-2-off.webp"); }
  .set1[aria-pressed="true"] { background-image: url("../assets/ui/swap-1-on.webp"); }
  .set2[aria-pressed="true"] { background-image: url("../assets/ui/swap-2-on.webp"); }
  .slot { display: grid; place-items: center; overflow: hidden; }
  /* The game lights identified items from behind */
  .slot.normal { background: #ffffff0d; }
  .slot.magic { background: #2a2a8f38; }
  .slot.rare { background: #8a7a1c2e; }
  .slot.unique, .slot.relic { background: #8a431538; }
  .slot:hover { box-shadow: inset 0 0 0 1px #c8aa6d99, inset 0 0 22px #c8aa6d33; }
  .slot[aria-pressed="true"] { box-shadow: inset 0 0 0 2px var(--gold), inset 0 0 26px #e8b45c59; }
  .slot img { max-width: 94%; max-height: 96%; min-height: 0; object-fit: contain; filter: drop-shadow(0 3px 4px #000); }
  .slot span { padding: 0 0.3rem; font: 0.9rem var(--title); text-align: center; }
  .pointed { position: fixed; z-index: 15; width: 380px; pointer-events: none; background: #000b; }
  .chip { display: flex; align-items: center; gap: 0.5rem; }
  .chip img { height: 34px; }
  .chip.magic { color: var(--magic); }
  .chip.rare { color: var(--rare); }
  .chip.unique { color: var(--unique); }
  summary { margin-bottom: 0.5rem; }
  textarea { width: 100%; resize: vertical; }
  .finding { padding: 0.5rem 0.7rem; margin-bottom: 0.5rem; background: #0007; border-left: 3px solid var(--line); }
  .finding.high { border-color: var(--bad); }
  .finding.medium { border-color: var(--gold); }
  .hint { margin-bottom: 0.4rem; }
  .stats { list-style: none; padding: 0; margin: 0; }
  .stats li:nth-child(odd) { background: #0007; }
  .stats button { width: 100%; display: flex; justify-content: space-between; gap: 1rem; padding: 0.14rem 0.5rem; font-family: var(--title); font-size: 1.05rem; }
  .stats button:disabled { opacity: 1; }
  .stats button:hover:not(:disabled) { color: var(--gold-bright); }
  .stats b { font-weight: 400; text-align: right; }
  .why { background: #000b; padding: 0.5rem 0.7rem; margin-bottom: 0.4rem; font-size: 0.94rem; overflow-x: auto; }
  td { padding: 0 0.7rem 0.1rem 0; vertical-align: top; }
</style>
