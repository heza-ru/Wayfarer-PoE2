<script lang="ts">
  import { engine } from "./api";
  import Dialog from "./Dialog.svelte";
  import { app, type View } from "./state.svelte";

  interface Hit {
    key: string;
    group: string;
    name: string;
    detail: string;
    go: () => void;
  }

  const PLACES: [string, View, boolean][] = [
    ["Home, characters and where to start", "start", false],
    ["Gear and stats", "character", true],
    ["Passive tree", "passives", true],
    ["Skills and gems", "skills", true],
    ["Enemy, buffs and combat settings", "settings", true],
    ["Find upgrades", "upgrades", true],
    ["Loot filter", "loot", false],
    ["Currency prices and castles", "market", false],
    ["Copy the build for an AI", "ai", false],
  ];
  const NAMES: Record<string, string> = { gem: "Gem", unique: "Unique", base: "Item type", keyword: "Rule", modifier: "Modifier", rune: "Rune", monster: "Monster", area: "Area", anoint: "Anointment", emotion: "Emotion", essence: "Essence", currency: "Currency" };
  const KINDS = Object.keys(NAMES);

  let query = $state("");
  let hits = $state<Hit[]>([]);
  let chosen = $state(0);
  let latest = 0;
  /** The list still belongs to what was typed before */
  let searching = $state(false);
  let entered = false;

  function open(view: View) {
    app.view = view;
    app.palette = false;
  }

  const places = (text: string): Hit[] =>
    PLACES.filter(([name, , needsBuild]) => (!needsBuild || app.build) && name.toLowerCase().includes(text)).map(([name, view]) => ({ key: `place ${view}`, group: "Go to", name, detail: "", go: () => open(view) }));

  $effect(() => {
    const text = query.trim();
    const turn = ++latest;
    chosen = 0;
    entered = false;
    // Reading `searching` here would start the search again each time it ends
    const worthwhile = text.length > 1;
    searching = worthwhile;
    if (!worthwhile) {
      hits = places(text.toLowerCase());
      return;
    }
    const timer = setTimeout(async () => {
      const passives = app.build ? engine("search_tree", { query: text, limit: 6 }).catch(() => null) : null;
      const [tree, ...data] = await Promise.all([passives, ...KINDS.map((kind) => engine("ai_search_data", { kind, query: text, limit: 4 }).catch(() => null))]);
      if (turn !== latest) return;
      const nodes: any[] = tree?.nodes ?? tree?.results ?? [];
      hits = [
        ...places(text.toLowerCase()),
        ...nodes.map((n) => ({
          key: `node ${n.id}`,
          group: "Passive",
          name: n.name,
          detail: (n.stats ?? []).join(" · "),
          go: () => {
            app.focusNode = n.id;
            open("passives");
          },
        })),
        ...data.flatMap((found, i) =>
          (found?.results ?? []).map((entry: any) => ({
            key: `${KINDS[i]} ${entry.id}`,
            group: NAMES[KINDS[i]],
            name: entry.name,
            detail: entry.type ?? entry.base ?? "",
            go: () => {
              app.search = { kind: KINDS[i], query: entry.name };
              open("library");
            },
          })),
        ),
      ];
      searching = false;
      if (entered) hits[0]?.go();
    }, 120);
    return () => clearTimeout(timer);
  });

  function keys(e: KeyboardEvent) {
    if (e.key === "ArrowDown") chosen = Math.max(0, Math.min(chosen + 1, hits.length - 1));
    else if (e.key === "ArrowUp") chosen = Math.max(chosen - 1, 0);
    else if (e.key === "Enter") {
      if (searching) entered = true;
      else hits[chosen]?.go();
    }
    else return;
    e.preventDefault();
    document.getElementById(`hit-${chosen}`)?.scrollIntoView({ block: "nearest" });
  }
</script>

<Dialog label="Search" high onclose={() => (app.palette = false)}>
  <div class="box slab">
    <input bind:value={query} onkeydown={keys} placeholder="Gem, item, passive, monster, rule or page" aria-label="Search" role="combobox" aria-expanded={hits.length > 0} aria-controls="hits" aria-autocomplete="list" aria-activedescendant={hits.length ? `hit-${chosen}` : undefined} />
    <ul id="hits" role="listbox" aria-label="Results" aria-busy={searching}>
      {#each hits as hit, i (hit.key)}
        <!-- The keys go to the box above, as in any list of suggestions -->
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <li id="hit-{i}" role="option" aria-selected={i === chosen} onclick={hit.go} onpointermove={() => (chosen = i)}>
          <span class="group">{hit.group}</span>
          <span class="name">{hit.name}</span>
          <span class="detail">{hit.detail}</span>
        </li>
      {/each}
    </ul>
    <p class={hits.length ? "unseen" : "none"} role="status">{searching ? "Searching…" : hits.length ? `${hits.length} found` : `Nothing found for “${query}”.`}</p>
  </div>
</Dialog>

<style>
  .box { width: min(800px, 92vw); padding: 0.7rem; background-color: #0e0d0b; filter: drop-shadow(0 10px 40px #000); }
  input { width: 100%; font-size: 1.25rem; padding: 0.6rem 1rem; }
  ul { list-style: none; margin: 0.5rem 0 0; padding: 0; max-height: 56vh; overflow: auto; }
  li[aria-selected="true"] { background: url("../assets/ui/list-on.webp") center / 100% 100%; }
  li { display: grid; grid-template-columns: 6.5rem minmax(9rem, auto) 1fr; gap: 0.8rem; align-items: center; padding: 0.4rem 1rem; cursor: url("../assets/ui/cursor-hover.png") 0 0, pointer; }
  .group { color: var(--muted); }
  .name { font: 1.1rem var(--title); color: var(--gold-bright); }
  .detail { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--muted); }
  li[aria-selected="true"] span { color: #fff; text-shadow: 0 1px 2px #000; }
  .none { padding: 0.8rem 1rem; color: var(--muted); }
</style>
