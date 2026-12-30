<script lang="ts">
  import { onMount } from "svelte";
  import { call } from "../lib/api";
  import Panel from "../lib/Panel.svelte";
  import { classPicture, facePicture } from "../lib/pictures.svelte";
  import { loadCharacters, loadRoster, openBuild, openCharacter, openOther, portrait, roster, signIn, signOut } from "../lib/roster.svelte";
  import { app, type View } from "../lib/state.svelte";
  import Tile from "../lib/Tile.svelte";

  /** Short lines from the wiki's class page. Marauder and Templar are not in the game yet. */
  const ABOUT: Record<string, string> = {
    Witch: "Occult spells: undead minions and chaos damage.",
    Ranger: "Bow skills.",
    Duelist: "Sword skills.",
    Shadow: "Dagger and trap skills.",
    Warrior: "Mace, warcry and shield skills.",
    Sorceress: "Elemental spells.",
    Huntress: "Spear skills.",
    Mercenary: "Crossbow and grenade skills.",
    Monk: "Unarmed and quarterstaff skills.",
    Druid: "Shapeshifting, animal minions and nature spells.",
  };
  const STEPS: { title: string; text: string; view?: View; needsBuild?: boolean }[] = [
    { title: "Bring something in", text: "Sign in, start a class, or paste a shared build." },
    { title: "Fix the character", text: "Resistances, empty gear and gems that no longer fit.", view: "character", needsBuild: true },
    { title: "Skills and passives", text: "See the links, then take the next points. Undo puts a change back.", view: "passives", needsBuild: true },
    { title: "Loot and prices", text: "A filter hides junk. The market shows what things sell for.", view: "loot" },
    { title: "Look it up", text: "Search finds a gem, item or rule. Ask an AI can read the open build.", view: "library" },
  ];
  const HABITS = "Class attributes first. A skill needs its level and attributes. Ascendancy comes after a trial. Campaign quests can raise life, spirit or resistances.";

  let filter = $state("");
  let shared = $state("");
  let chosenClass = $state("Witch");
  let ascendancy = $state("");
  let league = $state(sessionStorage.getItem("league") ?? "");
  let guide = $state(localStorage.getItem("home-guide") !== "off");

  const shown = $derived(roster.builds.filter((b) => b.name.toLowerCase().includes(filter.toLowerCase())));
  const recent = $derived(roster.builds[0]);
  const permanent = (name: string) => /Standard|Hardcore$|No league/.test(name);
  const leagues = $derived((Object.entries(Object.groupBy(roster.characters ?? [], (c) => c.league ?? "No league")) as [string, any[]][]).sort(([a], [b]) => Number(permanent(a)) - Number(permanent(b))));
  const chosen = $derived(app.classes.find((c) => c.name === chosenClass));
  const ascendancies = $derived(chosen?.ascendancies ?? []);
  const role = $derived(app.build && app.build.ascendClassName !== "None" ? app.build.ascendClassName : app.build?.className);
  const finding = $derived(app.findings[0]);

  onMount(() => {
    loadRoster();
    call("leagues").then((reply) => {
      league = reply.leagues?.[0] ?? "";
      if (league) sessionStorage.setItem("league", league);
    }, () => {});
  });

  function openShared(e: SubmitEvent) {
    e.preventDefault();
    openOther("Opening the shared build", "open_shared", { shared });
  }

  function setGuide(on: boolean) {
    guide = on;
    localStorage.setItem("home-guide", on ? "on" : "off");
  }

  const go = (view: View) => (app.view = view);
  const browse = (url: string) => call("browse", { url });
</script>

<div class={["board", "home", { guided: guide }]}>
  <section class="lead" aria-label="Where to start">
    <div class="words">
      <p class="kicker">{league ? `League now: ${league}` : "Path of Exile 2"}</p>
      {#if app.build}
        <h2>Continue {app.file ?? app.build.name}</h2>
        <p>{finding ? `Level ${app.build.level} ${role}. First thing to look at: ${finding.message[0].toUpperCase()}${finding.message.slice(1)}` : `Level ${app.build.level} ${role}. Nothing urgent showed up on the last check.`}</p>
      {:else if recent}
        <h2>Welcome back</h2>
        <p>Open a saved build, sign in and load a character, or start a new class. Nothing here changes the game.</p>
      {:else}
        <h2>Start here</h2>
        <p>Pick a class, sign in, or paste a build. The steps below go from the first click to the later screens.</p>
      {/if}
    </div>
    <div class="row wrap actions">
      {#if app.build}
        <button class="main" onclick={() => go("character")}>Open the character</button>
        <button onclick={() => go("passives")}>Passives</button>
        <button onclick={() => go("upgrades")}>Upgrades</button>
      {:else if recent}
        <button class="main" onclick={() => openBuild(recent.name)}>Open the latest build</button>
        {#if !roster.signedIn}<button disabled={roster.signing} onclick={signIn}>Sign in</button>{/if}
      {:else if !roster.signedIn}
        <button class="main" disabled={roster.signing} onclick={signIn}>Sign in</button>
      {/if}
      <button class="chip" onclick={() => go("loot")}>Loot filter</button>
      <button class="chip" onclick={() => go("market")}>Prices</button>
      <button class="chip" onclick={() => (app.palette = true)}>Search</button>
      {#if !guide}<button class="quiet" onclick={() => setGuide(true)}>Show the steps</button>{/if}
    </div>
  </section>

  {#if guide}
    <Panel title="First time, or coming back" wide>
      <div class="stack">
        <p class="muted">{HABITS}</p>
        <ol class="steps">
          {#each STEPS as step, i (step.title)}
            <li>
              <div class="row between">
                <b>{i + 1}. {step.title}</b>
                {#if step.view && (!step.needsBuild || app.build)}<button class="quiet" onclick={() => go(step.view!)}>Go</button>{/if}
              </div>
              <span>{step.text}</span>
            </li>
          {/each}
        </ol>
        <div class="row between">
          <p class="muted">Class notes from the Path of Exile 2 Wiki. Marauder and Templar are not in the game yet. <button class="link wiki" onclick={() => browse("https://www.poe2wiki.net/wiki/Character_class")}>Classes on the wiki</button> · <button class="link wiki" onclick={() => browse("https://pathofexile2.com/")}>Official site</button></p>
          <button class="quiet" onclick={() => setGuide(false)}>Hide these steps</button>
        </div>
      </div>
    </Panel>
  {/if}

  <Panel title="My characters">
    {#if !roster.signedIn}
      <div class="stack">
        <p>Sign in at pathofexile.com to load a character exactly as it is in the game. The app never sees your password.</p>
        <div><button class="main" disabled={roster.signing} onclick={signIn}>Sign in</button></div>
        <p role="status">{roster.signing ? "Allow access in your browser, then come back here. You can use the app meanwhile." : ""}</p>
      </div>
    {:else}
      <div class="row bar">
        <span class="grow muted">{roster.asking ? "Asking the game for your characters…" : "Opening a character replaces the copy in the app, so nothing old stays behind."}</span>
        <button class="quiet" disabled={roster.asking} onclick={loadCharacters}>Refresh</button>
        <button class="quiet" onclick={signOut}>Sign out</button>
      </div>
      {#if roster.problem}<p class="bad">{roster.problem}</p>{/if}
      {#each leagues as [name, characters] (name)}
        <h3>{name}</h3>
        <div class="tiles">
          {#each characters as c (c.id ?? c.name)}
            <Tile face={portrait(c.class)} name={c.name} detail="Level {c.level} {c.class}" more={roster.current === c.name ? "Open now" : ""} pressed={roster.current === c.name} onclick={() => openCharacter(c)} />
          {/each}
        </div>
      {:else}
        {#if roster.characters}<p>No Path of Exile 2 characters on this account.</p>{/if}
      {/each}
      {#if app.build && roster.characters?.length}<label class="row"><input type="checkbox" bind:checked={roster.keepSettings} /> Keep combat settings and notes from the open build</label>{/if}
    {/if}
  </Panel>

  <Panel title="A new character">
    <div class="stack" id="new-character">
      <p class="muted">Play the plan in the game, then sign in to load the real character.</p>
      <div class="classes" role="group" aria-label="Class">
        {#each app.classes as c (c.id)}
          <button class="link" aria-pressed={chosenClass === c.name} aria-label={c.name} title={c.name} onclick={() => ((chosenClass = c.name), (ascendancy = ""))}><img src={classPicture(c.name, chosenClass === c.name)} alt="" /></button>
        {/each}
      </div>
      {#if chosen}<p><b>{chosen.name}.</b> {ABOUT[chosen.name] ?? ""} Starts with {chosen.str} Strength, {chosen.dex} Dexterity and {chosen.int} Intelligence. <span class="muted">From the Path of Exile 2 Wiki.</span></p>{/if}
      <button class="main" disabled={!chosen} onclick={() => openOther("Creating", "new", { class: chosenClass, ascendancy: ascendancy || undefined })}>Begin</button>
      <details>
        <summary>Choose an ascendancy, or leave it for later</summary>
        <div class="faces" role="group" aria-label="Ascendancy">
          {#each [{ name: "", internalId: chosenClass }, ...ascendancies] as a (a.name)}
            <button class="link" aria-pressed={ascendancy === a.name} title={a.name || "Choose an ascendancy later"} onclick={() => (ascendancy = a.name)}><img src={facePicture(a.internalId)} alt="" /><span>{a.name || "Later"}</span></button>
          {/each}
        </div>
      </details>
    </div>
  </Panel>

  <Panel title="Saved builds">
    {#if roster.builds.length > 6}<input class="filter" bind:value={filter} placeholder="Filter by name" aria-label="Filter builds" />{/if}
    <div class="tiles">
      {#each shown as b (b.name)}
        <Tile face={portrait(b.class)} name={b.name} detail={b.class ? `Level ${b.level} ${b.class}` : ""} more={new Date(b.modified_unix * 1000).toLocaleDateString()} pressed={app.file === b.name} onclick={() => openBuild(b.name)} />
      {:else}
        <p class="muted">{filter ? "No build has that in its name." : "No saved builds yet. Builds from Path of Building appear here too."}</p>
      {/each}
    </div>
  </Panel>

  <Panel title="Someone's build">
    <form class="stack" onsubmit={openShared}>
      <p>Paste a link or a Path of Building code. Character then says whether that build still works on this version of the game.</p>
      <textarea rows="2" bind:value={shared} aria-label="Link or code" placeholder="Link or Path of Building code"></textarea>
      <button class="main" disabled={!shared.trim()}>Open</button>
    </form>
  </Panel>
</div>

<style>
  /* Home is a page, not a locked grid: each panel keeps its content, and the page scrolls */
  .board.home, .board.home.guided { grid-template-columns: minmax(0, 1.15fr) minmax(0, 1fr); grid-template-rows: none; grid-auto-rows: max-content; align-content: start; overflow: auto; gap: 0.35rem 1rem; padding-top: 0.1rem; }
  .board.home > :global(*) { min-height: max-content; }
  .board.home :global(section .body) { flex: none; min-height: auto; max-height: 16rem; overflow: auto; margin-top: 0.55rem; margin-bottom: 12px; }
  .board.home :global(section.wide .body) { max-height: none; }
  .board.home :global(.stack) { gap: 0.4rem; }
  .lead { grid-column: 1 / -1; display: flex; flex-wrap: wrap; justify-content: space-between; gap: 0.5rem 1rem; align-items: end; padding: 0.15rem 0.3rem 0.2rem; }
  .words { min-width: 0; flex: 1 1 22rem; }
  .kicker { color: var(--gold); font-family: var(--title); }
  h2 { margin: 0.05rem 0 0.15rem; }
  .actions { justify-content: flex-end; }
  .steps { margin: 0; padding: 0; list-style: none; display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: 0.4rem; }
  .steps li { display: flex; flex-direction: column; gap: 0.1rem; min-width: 0; padding: 0.25rem 0.4rem 0.3rem; background: #0006; }
  .steps span { color: var(--muted); }
  .steps button { min-height: 1.5rem; padding: 0; }
  .wiki { color: var(--gold); }
  .tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); gap: 0.6rem; }
  h3 { margin: 0.5rem 0 0.4rem; }
  label { margin-top: 0.7rem; }
  .classes { display: grid; grid-template-columns: repeat(10, 40px); justify-content: center; gap: 0.2rem 0.35rem; }
  .classes img { display: block; width: 40px; height: 40px; }
  .classes button:hover img { filter: brightness(1.25); }
  .faces { display: grid; grid-template-columns: repeat(auto-fit, minmax(58px, 78px)); justify-content: center; gap: 0.45rem; }
  .faces button { display: flex; flex-direction: column; text-align: center; font: 0.88rem/1.1 var(--title); color: var(--muted); }
  .faces img { display: block; width: 100%; margin-bottom: 0.2rem; border: 1px solid #000; outline: 1px solid var(--line); filter: brightness(0.65); }
  .faces button:hover img { filter: none; }
  .faces [aria-pressed="true"] { color: var(--gold-bright); }
  .faces [aria-pressed="true"] img { filter: none; outline: 2px solid var(--gold); box-shadow: 0 0 12px #e8b45c80; }
  .filter { margin-bottom: 0.8rem; width: min(280px, 100%); }
  textarea { resize: none; width: 100%; }
  details { margin-top: 0.2rem; }
  @container screen (max-width: 70rem) {
    .steps { grid-template-columns: 1fr 1fr; }
    .classes { grid-template-columns: repeat(5, 40px); }
  }
  @container screen (max-width: 62rem) {
    .actions { justify-content: flex-start; }
    .steps { grid-template-columns: 1fr; }
  }
</style>
