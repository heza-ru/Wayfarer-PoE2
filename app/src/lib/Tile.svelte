<script lang="ts">
  /** A character or build to open, with its portrait */
  let { face, name, detail, more = "", pressed = false, onclick }: { face: string | null; name: string; detail: string; more?: string; pressed?: boolean; onclick: () => void } = $props();
</script>

<button class="entry" aria-pressed={pressed} title={name} {onclick}>
  <span class="face">{#if face}<img src={face} alt="" loading="lazy" />{/if}</span>
  <span class="words"><b>{name}</b><span>{detail}</span>{#if more}<span class="more">{more}</span>{/if}</span>
</button>

<style>
  button { display: flex; align-items: center; gap: 0.7rem; width: 100%; min-width: 0; padding: 0.4rem; }
  .face { flex: none; width: 76px; height: 60px; background: #000; border: 1px solid #000; outline: 1px solid #6e5f3f; }
  .face img { display: block; width: 100%; height: 100%; object-fit: cover; }
  .words { min-width: 0; font: 1rem/1.3 var(--body); color: var(--text); }
  .words > * { display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  b { font: 400 1.15rem/1.25 var(--title); color: var(--gold-bright); }
  .more { color: var(--muted); font-size: 0.92rem; }
  [aria-pressed="true"] .more { color: inherit; }
</style>
