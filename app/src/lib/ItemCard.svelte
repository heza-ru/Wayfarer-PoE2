<script lang="ts">
  import { assetUrl } from "./api";

  let { item, note = "" }: { item: any; note?: string } = $props();

  const HEADERS: Record<string, string> = { NORMAL: "white", MAGIC: "magic", RARE: "rare", UNIQUE: "unique", RELIC: "foil" };
  const art = $derived(HEADERS[item.rarity] ?? "white");
  const [title, base] = $derived.by(() => {
    const at = item.name.indexOf(", ");
    return at > 0 ? [item.name.slice(0, at), item.name.slice(at + 2)] : [item.name, ""];
  });
  const sections = $derived(
    [item.enchants, item.implicits, item.rune_mods, item.explicits].filter((lines) => lines?.length),
  );
</script>

<article class="{art} fade">
  <header class={{ double: base }}>
    <img src={assetUrl(`Assets/itemsheader${art}left.png`)} alt="" />
    <div class="middle" style:background-image="url({assetUrl(`Assets/itemsheader${art}middle.png`)})">
      <span>{title}</span>
      {#if base}<span>{base}</span>{/if}
    </div>
    <img src={assetUrl(`Assets/itemsheader${art}right.png`)} alt="" />
  </header>
  <div class="lines">
    {#if item.quality}<p>Quality: <span class="mod">+{item.quality}%</span></p>{/if}
    {#if item.item_level}<p>Item Level: <span class="value">{item.item_level}</span></p>{/if}
    {#each sections as lines, i (i)}
      <img class="line" src={assetUrl(`Assets/itemsseparator${art}.png`)} alt="" />
      {#each lines as line, j (j)}<p class="mod">{line}</p>{/each}
    {/each}
    {#if item.corrupted}<p class="bad">Corrupted</p>{/if}
    {#if note}<p class="muted">{note}</p>{/if}
  </div>
</article>

<style>
  article { background: #000000d9; text-align: center; font-family: var(--title); font-size: 1.05rem; line-height: 1.38; box-shadow: 0 4px 18px #000; }
  .white { --ink: #c8c8c8; }
  .magic { --ink: var(--magic); }
  .rare { --ink: var(--rare); }
  .unique { --ink: var(--unique); }
  .foil { --ink: #82ad6a; }
  header { display: flex; height: 38px; }
  header.double { height: 60px; }
  header > img { height: 100%; }
  .middle { flex: 1; display: flex; flex-direction: column; justify-content: center; min-width: 0; background-size: auto 100%; font-size: 1.22rem; line-height: 1.2; color: var(--ink); text-shadow: 0 1px 2px #000; }
  .lines { padding: 0.5rem 0.9rem 0.8rem; color: #7f7f7f; }
  .value { color: #fff; }
  .line { display: block; width: 80%; height: 4px; margin: 0.4rem auto; }
</style>
