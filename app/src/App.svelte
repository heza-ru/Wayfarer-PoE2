<script lang="ts">
  import { isTauri } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount } from "svelte";
  import Dialog from "./lib/Dialog.svelte";
  import Palette from "./lib/Palette.svelte";
  import Switcher from "./lib/Switcher.svelte";
  import { call } from "./lib/api";
  import { app, loadClasses, save, step, type View } from "./lib/state.svelte";
  import Ai from "./views/Ai.svelte";
  import Character from "./views/Character.svelte";
  import Library from "./views/Library.svelte";
  import Loot from "./views/Loot.svelte";
  import Market from "./views/Market.svelte";
  import Passives from "./views/Passives.svelte";
  import Settings from "./views/Settings.svelte";
  import Skills from "./views/Skills.svelte";
  import Start from "./views/Start.svelte";
  import Upgrades from "./views/Upgrades.svelte";

  const VIEWS: { id: View; name: string; needsBuild: boolean }[] = [
    { id: "start", name: "Home", needsBuild: false },
    { id: "character", name: "Character", needsBuild: true },
    { id: "passives", name: "Passives", needsBuild: true },
    { id: "skills", name: "Skills", needsBuild: true },
    { id: "settings", name: "Combat", needsBuild: true },
    { id: "upgrades", name: "Upgrades", needsBuild: true },
    { id: "loot", name: "Loot", needsBuild: false },
    { id: "market", name: "Market", needsBuild: false },
    { id: "library", name: "Library", needsBuild: false },
    { id: "ai", name: "Ask an AI", needsBuild: false },
  ];

  const title = $derived(VIEWS.find((view) => view.id === app.view)!.name);

  let size = $state(Number(localStorage.getItem("text-size")) || 17);
  let scenes = $state(localStorage.getItem("backgrounds") === "on");
  let naming = $state(false);
  let name = $state("");
  let release = $state({ game: "1.0.1", note: "Checking GitHub for a newer release…", url: "https://github.com/heza-ru/wayfarer-poe2/releases", state: "checking" });

  $effect(() => {
    document.documentElement.style.fontSize = `${size}px`;
    localStorage.setItem("text-size", String(size));
    localStorage.setItem("backgrounds", scenes ? "on" : "off");
  });

  function startSave() {
    if (naming || app.saved) return;
    if (app.file) save(app.file, true);
    else {
      name = app.build.name ?? "";
      naming = true;
    }
  }

  function stopNaming() {
    naming = false;
    if (app.notice?.bad) app.notice = null;
  }

  async function finishSave(e: SubmitEvent) {
    e.preventDefault();
    if (await save(name, false)) naming = false;
  }

  onMount(() => {
    loadClasses();
    call("release").then((reply) => (release = reply), () => (release = { ...release, state: "unknown", note: "GitHub could not be reached. This copy follows Path of Exile 2 1.0.1 and can still be used." }));
    const keys = (e: KeyboardEvent) => {
      if (!e.ctrlKey || e.altKey) return;
      const key = e.key.toLowerCase();
      const typing = e.target instanceof HTMLElement && e.target.matches("input, textarea");
      if (naming) {
        if (key !== "s" && key !== "k") return;
      } else if (key === "k") app.palette = !app.palette;
      else if (key === "s" && app.build) startSave();
      else if (key === "z" && !typing && app.build) step(e.shiftKey ? "redo" : "undo");
      else if (key === "y" && !typing && app.build) step("redo");
      else return;
      e.preventDefault();
    };
    const leaving = (e: BeforeUnloadEvent) => {
      if (!app.saved) e.preventDefault();
    };
    window.addEventListener("keydown", keys);
    window.addEventListener("beforeunload", leaving);
    // The desktop window closes without asking the page
    const closing = isTauri()
      ? getCurrentWindow().onCloseRequested((e) => {
          if (!app.saved && !confirm("This build has changes that are not saved. Close anyway?")) e.preventDefault();
        })
      : null;
    return () => {
      closing?.then((stop) => stop());
      window.removeEventListener("keydown", keys);
      window.removeEventListener("beforeunload", leaving);
    };
  });
</script>

<svelte:head><title>{title} - Wayfarer</title></svelte:head>

<div class="shell">
  <header>
    <Switcher />
    <h1>{title}</h1>
    <div class="tools">
      <button class="quiet" disabled={!app.history.undo} title={app.history.undo ? `Undo: ${app.history.undo}` : "Nothing to undo"} onclick={() => step("undo")}>Undo</button>
      <button class="quiet" disabled={!app.history.redo} title={app.history.redo ? `Redo: ${app.history.redo}` : "Nothing to redo"} onclick={() => step("redo")}>Redo</button>
      <button class="main" disabled={!app.build || app.saved} title="Save the open build (Ctrl S)" onclick={startSave}>{app.saved ? "Saved" : "Save"}</button>
    </div>
  </header>
  <div class="tabs">
    <nav aria-label="Main">
      {#each VIEWS as view (view.id)}
        <button class="tab" aria-current={app.view === view.id ? "page" : undefined} disabled={view.needsBuild && !app.build} onclick={() => (app.view = view.id)}>{view.name}</button>
      {/each}
    </nav>
    <button class="search" onclick={() => (app.palette = true)}>Search <kbd>Ctrl K</kbd></button>
  </div>

  <main class={[app.view, scenes && "scenes"]}>
    {#if app.view === "start"}<Start />
    {:else if app.view === "character"}<Character />
    {:else if app.view === "passives"}<Passives />
    {:else if app.view === "skills"}<Skills />
    {:else if app.view === "settings"}<Settings />
    {:else if app.view === "upgrades"}<Upgrades />
    {:else if app.view === "loot"}<Loot />
    {:else if app.view === "market"}<Market />
    {:else if app.view === "library"}<Library />
    {:else if app.view === "ai"}<Ai />
    {/if}
  </main>

  <footer>
    <span role="status" class="grow">{#if app.busy}<i class="gear"></i>{app.busy}…{/if}</span>
    <label><input type="checkbox" bind:checked={scenes} /> Backgrounds</label>
    <label>Text size <input type="range" min="14" max="24" bind:value={size} /></label>
    <button class="quiet version" title={release.note} onclick={() => call("browse", { url: release.url }).catch(() => {})}>{release.state === "behind" ? "Update on GitHub" : `Game ${release.game}`}</button>
    <span class="muted">This product isn't affiliated with or endorsed by Grinding Gear Games in any way.</span>
  </footer>
</div>

<!-- Always there, because screen readers only follow regions they already know -->
<div role="alert">{#if app.notice?.bad}{@render notice(app.notice.text)}{/if}</div>
<div role="status">{#if app.notice && !app.notice.bad}{@render notice(app.notice.text)}{/if}</div>
{#snippet notice(text: string)}
  <div class={{ notice: true, wrong: app.notice?.bad }}><span>{text}</span><button class="quiet" onclick={() => (app.notice = null)}>Close</button></div>
{/snippet}

{#if naming}
  <Dialog label="Save this build" onclose={stopNaming}>
    <form onsubmit={finishSave} class="stack slab">
      <h2>Save this build</h2>
      <input bind:value={name} aria-label="Build name" required maxlength="100" />
      {#if app.notice?.bad}<p class="bad">{app.notice.text}</p>{/if}
      <div class="row">
        <button class="main" type="submit">Save</button>
        <button type="button" onclick={stopNaming}>Cancel</button>
      </div>
    </form>
  </Dialog>
{/if}

{#if app.palette}<Palette />{/if}

<style>
  .shell { height: 100%; display: grid; grid-template-rows: auto auto 1fr auto; background: url("./assets/ui/stone.webp") 0 0 / 186px; }
  .shell > header { display: grid; grid-template-columns: 1fr minmax(0, 668px) 1fr; align-items: center; position: relative; z-index: 2; }
  h1 { align-self: start; aspect-ratio: 1326 / 174; container-type: inline-size; background: url("./assets/ui/titlebar.webp") center / 100% 100%; mask: linear-gradient(90deg, #0000, #000 12%, #000 88%, #0000); color: #0d0803; text-align: center; text-shadow: 0 0 6px #ffeebe99; font-size: 1.55rem; line-height: 0; padding-top: 9.6%; }
  .tools { display: flex; justify-content: flex-end; gap: 0.3rem; align-items: center; padding: 0 1.2rem; }
  .tabs { display: flex; flex-wrap: wrap-reverse; justify-content: space-between; align-items: center; padding: 0 1.2rem; border-bottom: 1px solid #5a5649; position: relative; z-index: 1; }
  /* Every tab is as wide as the widest. The stone starts 8px inside its picture, 4 of them under its neighbour, so the row is moved out to meet the panels' edge. */
  nav { display: grid; grid-auto-flow: column; grid-auto-columns: minmax(0, 1fr); align-self: flex-end; max-width: calc(100% + 8px); margin: 0 -4px -1px; }
  .tab { min-height: 2.2rem; margin: 0 -4px; padding: 0.15rem 0 0; border-width: 0 20px; border-image: url("./assets/ui/tab.webp") 0 48 fill / 0 24px; font-size: min(1.05rem, 1.5vw); white-space: nowrap; color: var(--text); }
  .tab:hover:not(:disabled), .tab:active:not(:disabled) { border-image-source: url("./assets/ui/tab-hover.webp"); }
  .tab[aria-current], .tab[aria-current]:hover:not(:disabled) { border-image-source: url("./assets/ui/tab-on.webp"); color: #fff; z-index: 1; }
  .search { min-height: 2rem; margin: 3px 0 3px auto; border: 1px solid transparent; border-image: url("./assets/ui/search.webp") 10 fill / 5px; padding: 0.1rem 0.8rem; color: var(--muted); }
  .search:hover:not(:disabled), .search:active:not(:disabled) { border-image-source: url("./assets/ui/search.webp"); }
  kbd { font: 0.8rem var(--body); border: 1px solid var(--line); padding: 0 0.3rem; margin-left: 0.6rem; }
  main { container: screen / size; min-height: 0; overflow: hidden; padding-top: 0.5rem; background: #0006; }
  main.scenes { background: var(--scene, none) center top / cover; box-shadow: inset 0 0 160px #000; }
  main.start { --scene: linear-gradient(#0003, #0009), url("./assets/ui/scene-camp.webp"); }
  main.character { --scene: linear-gradient(#0006, #000a), url("./assets/ui/scene-plaza.webp"); }
  main.skills { --scene: linear-gradient(#0006, #000a), url("./assets/ui/scene-beast.webp"); }
  main.settings { --scene: linear-gradient(#0006, #000a), url("./assets/ui/scene-ruins.webp"); }
  main.upgrades { --scene: linear-gradient(#0006, #000a), url("./assets/ui/scene-forest.webp"); }
  main.loot { --scene: linear-gradient(#0006, #000a), url("./assets/ui/scene-desert.webp"); }
  main.market { --scene: linear-gradient(#0006, #000a), url("./assets/ui/scene-town.webp"); }
  main.library { --scene: linear-gradient(#0006, #000a), url("./assets/ui/scene-desert.webp"); }
  main.ai { --scene: linear-gradient(#0006, #000a), url("./assets/ui/scene-ship.webp"); }
  main.passives { padding: 0; }
  footer { display: flex; gap: 1.2rem; align-items: center; min-height: 32px; padding: 0.1rem 0.9rem; font-size: 0.88rem; border-top: 1px solid #38352d; }
  .version { min-height: 0; padding: 0.1rem 0.4rem; font-size: 0.88rem; white-space: nowrap; }
  footer .muted { white-space: nowrap; }
  footer label { display: flex; gap: 0.5rem; align-items: center; }
  footer input[type="range"] { width: 110px; }
  footer input[type="checkbox"] { width: max(24px, 1.3rem); height: max(24px, 1.3rem); }
  .gear { display: inline-block; width: 24px; height: 24px; margin-right: 0.5rem; vertical-align: middle; background: url("./assets/ui/gear.webp") center / contain; }
  @media (prefers-reduced-motion: no-preference) { .gear { animation: turn 3s linear infinite; } }
  @keyframes turn { to { rotate: 360deg; } }
  .notice { position: fixed; bottom: 2.8rem; left: 50%; translate: -50% 0; z-index: 30; display: flex; gap: 0.8rem; align-items: center; max-width: min(720px, 90vw); padding: 0.4rem 0.6rem 0.4rem 1.4rem; font: 1rem var(--body); background: #0c0b0af5; border: 1px solid var(--good); box-shadow: 0 6px 30px #000; }
  .notice.wrong { border-color: var(--bad); }
  form { width: min(430px, 90vw); padding: 1.2rem 1.4rem; background-color: #11100e; }
  @media (max-width: 1100px) { .tab { border-width: 0 12px; } h1 { font-size: 1.2rem; } .shell > header { grid-template-columns: 1fr minmax(0, 440px) auto; } }
</style>
