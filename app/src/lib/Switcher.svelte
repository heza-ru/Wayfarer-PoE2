<script lang="ts">
  import { loadRoster, openBuild, openCharacter, portrait, roster } from "./roster.svelte";
  import { app } from "./state.svelte";
  import Tile from "./Tile.svelte";

  const RECENT = 6;

  let open = $state(false);
  let root: HTMLElement;
  let opener: HTMLButtonElement;

  const role = $derived(app.build && app.build.ascendClassName !== "None" ? app.build.ascendClassName : app.build?.className);

  function toggle() {
    open = !open;
    if (open) loadRoster();
  }

  function choose(task: () => unknown) {
    open = false;
    task();
  }
</script>

<svelte:window
  onfocusin={(e) => open && !root.contains(e.target as Node) && (open = false)}
  onpointerdown={(e) => open && !root.contains(e.target as Node) && (open = false)}
  onkeydown={(e) => {
    if (e.key !== "Escape" || !open) return;
    open = false;
    opener.focus();
  }}
/>

<div class="switcher" bind:this={root}>
  <button bind:this={opener} class="link who" aria-expanded={open} title="Switch character or build" onclick={toggle}>
    {#if app.build}
      <img src={portrait(role)} alt="" />
      <span class="words"><b>{app.file ?? app.build.name}</b><span>Level {app.build.level} {role}</span></span>
    {:else}
      <span class="words"><b>Choose a character</b></span>
    {/if}
    <i></i>
  </button>
  {#if open}
    <div class="menu slab">
      <h3>My characters</h3>
      {#if roster.characters?.length}
        {#each roster.characters as c (c.id ?? c.name)}
          <Tile face={portrait(c.class)} name={c.name} detail="Level {c.level} {c.class}" more={c.league ?? ""} pressed={roster.current === c.name} onclick={() => choose(() => openCharacter(c))} />
        {/each}
      {:else}
        <p class="muted">{roster.asking ? "Asking the game…" : roster.signedIn ? roster.problem || "None on this account." : "Sign in on the Home screen to see them here."}</p>
      {/if}
      <h3>Recent builds</h3>
      {#each roster.builds.slice(0, RECENT) as b (b.name)}
        <Tile face={portrait(b.class)} name={b.name} detail={b.class ? `Level ${b.level} ${b.class}` : ""} pressed={app.file === b.name} onclick={() => choose(() => openBuild(b.name))} />
      {:else}
        <p class="muted">No saved builds yet.</p>
      {/each}
      <button onclick={() => choose(() => (app.view = "start"))}>Home</button>
    </div>
  {/if}
</div>

<style>
  .switcher { position: relative; min-width: 0; padding: 0 1.2rem; }
  .who { display: flex; gap: 0.7rem; align-items: center; max-width: 100%; }
  .who img { height: 64px; border: 1px solid #000; outline: 1px solid #6e5f3f; }
  .who:hover img { outline-color: var(--gold-bright); }
  .words { min-width: 0; }
  .words > * { display: block; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .words b { font: 400 1.2rem/1.2 var(--title); color: var(--gold-bright); }
  i { flex: none; width: 22px; height: 18px; background: url("../assets/ui/down.webp") center / contain no-repeat; }
  .menu { position: absolute; z-index: 18; top: calc(100% + 6px); left: 1.2rem; width: 370px; max-height: calc(100vh - 140px); overflow: auto; display: flex; flex-direction: column; gap: 0.4rem; background-color: #100f0d; filter: drop-shadow(0 10px 30px #000); }
  .menu > :global(*) { flex-shrink: 0; }
  h3:not(:first-child) { margin-top: 0.5rem; }
  @media (max-width: 1100px) { .who img { display: none; } }
</style>
