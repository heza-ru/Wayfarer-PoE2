<script lang="ts">
  import { call, engine } from "../lib/api";
  import Panel from "../lib/Panel.svelte";
  import { itemPicture, skillPicture } from "../lib/pictures.svelte";
  import { app, notify } from "../lib/state.svelte";

  const KINDS: [string, string][] = [
    ["gem", "Gems"],
    ["unique", "Uniques"],
    ["base", "Item types"],
    ["modifier", "Modifiers"],
    ["rune", "Runes"],
    ["keyword", "Rules"],
    ["monster", "Monsters"],
    ["area", "Areas"],
    ["anoint", "Anointments"],
    ["emotion", "Emotions"],
    ["essence", "Essences"],
    ["affinity", "Affinities"],
    ["charm_empowerment", "Charm powers"],
    ["currency", "Currency"],
  ];
  const HIDDEN = new Set(["kind", "id", "name", "attribute_weights"]);

  let found = $state.raw<{ total: number; results: any[] } | null>(null);
  let wiki = $state<any[]>([]);
  let wikiNote = $state("");

  $effect(() => {
    const { kind, query } = app.search;
    const timer = setTimeout(async () => {
      const reply = await engine("ai_search_data", { kind, query, limit: 50 }).catch((e) => (notify(e.message, true), null));
      if (reply && kind === app.search.kind && query === app.search.query) found = { total: reply.total, results: reply.results ?? [] };
    }, 120);
    return () => clearTimeout(timer);
  });

  // The wiki is a shared public service, so it is only asked once typing has stopped
  $effect(() => {
    const query = app.search.query.trim();
    wiki = [];
    wikiNote = query.length < 3 ? "Type a name to find matching pages on poe2wiki.net." : "Asking the wiki…";
    if (query.length < 3) return;
    const timer = setTimeout(async () => {
      const reply = await call("wiki", { query }).catch(() => null);
      if (query !== app.search.query.trim()) return;
      wiki = reply?.pages ?? [];
      wikiNote = reply ? "The wiki has no page about this." : "The wiki could not be reached.";
    }, 900);
    return () => clearTimeout(timer);
  });

  const label = (key: string) => (key[0].toUpperCase() + key.slice(1)).replaceAll("_", " ");
  function show(value: any): string {
    if (Array.isArray(value)) return value.map(show).join(value.some((v) => typeof v === "object" || String(v).length > 24) ? "\n" : ", ");
    if (value && typeof value === "object") return Object.entries(value).map(([k, v]) => `${label(k)}: ${show(v)}`).join("\n");
    return String(value);
  }
  const fields = (entry: any) => Object.entries(entry).filter(([key, value]) => !HIDDEN.has(key) && value !== null && value !== "");
</script>

<div class="board">
  <Panel title="Library">
    <div class="stack">
      <input bind:value={app.search.query} placeholder="Words to find, such as spirit amulet" aria-label="Search the library" />
      <div class="row wrap" role="group" aria-label="Kind">
        {#each KINDS as [kind, name] (kind)}<button class="chip" aria-pressed={app.search.kind === kind} onclick={() => (app.search.kind = kind)}>{name}</button>{/each}
      </div>
      <p class="muted" role="status">{found ? `${found.total} found${found.total > 50 ? ", showing 50" : ""}` : "Looking…"}</p>
      <div class="cards">
        {#each found?.results ?? [] as entry (entry.id)}
          {const picture = $derived(app.search.kind === "gem" ? skillPicture(entry.name) : itemPicture(entry.name))}
          <article class="slab">
            <h3>{#if picture}<img src={picture} alt="" loading="lazy" />{/if}{entry.name}</h3>
            <dl>{#each fields(entry) as [key, value] (key)}<dt>{label(key)}</dt><dd>{show(value)}</dd>{/each}</dl>
          </article>
        {/each}
      </div>
    </div>
  </Panel>
  <Panel title="On the wiki">
    {#each wiki as page (page.title)}
      <button class="link wiki" onclick={() => call("browse", { url: `https://www.poe2wiki.net/wiki/${encodeURIComponent(page.title.replaceAll(" ", "_"))}` }).catch((e) => notify(e.message, true))}><b>{page.title}</b><span class="muted">{page.summary}</span></button>
    {:else}
      <p class="muted">{wikiNote}</p>
    {/each}
  </Panel>
</div>

<style>
  .board { grid-template-columns: minmax(0, 3fr) minmax(0, 1fr); }
  .cards { display: grid; grid-template-columns: repeat(auto-fill, minmax(290px, 1fr)); gap: 0.7rem; }
  h3 { display: flex; align-items: center; gap: 0.7rem; }
  h3 img { max-width: 52px; max-height: 84px; }
  dl { margin: 0.3rem 0 0; }
  dt { color: var(--muted); font-size: 0.88rem; }
  dd { margin: 0 0 0.3rem; white-space: pre-line; overflow-wrap: anywhere; }
  .wiki { display: flex; flex-direction: column; padding: 0.4rem 0; border-bottom: 1px solid var(--line-dim); }
  .wiki b { font: 400 1.1rem var(--title); color: var(--gold-bright); }
</style>
