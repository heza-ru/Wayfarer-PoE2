<script lang="ts">
  /** An item's name as the game draws it on the ground */
  interface Props {
    name: string;
    size: number;
    rarity?: string;
    text?: number[];
    border?: number[];
    background?: number[];
    beam?: string | null;
    icon?: { color: string; shape: string } | null;
    sound?: string | null;
  }
  let { name, size, rarity = "Normal", text, border, background, beam, icon, sound }: Props = $props();

  const RARITY: Record<string, number[]> = { Normal: [200, 200, 200], Magic: [136, 136, 255], Rare: [255, 255, 119], Unique: [175, 96, 37] };
  const COLORS: Record<string, string> = { Red: "#ff3b30", Green: "#3ddc5a", Blue: "#4b7bff", Brown: "#9a6236", White: "#ffffff", Yellow: "#ffe14a", Cyan: "#4be8f5", Grey: "#a0a0a0", Orange: "#ff9430", Pink: "#ff86c8", Purple: "#b45cff" };
  const SHAPES: Record<string, string> = {
    Circle: "circle(48%)",
    Diamond: "polygon(50% 0, 100% 50%, 50% 100%, 0 50%)",
    Hexagon: "polygon(25% 5%, 75% 5%, 100% 50%, 75% 95%, 25% 95%, 0 50%)",
    Square: "inset(8%)",
    Star: "polygon(50% 0, 62% 35%, 100% 38%, 70% 60%, 81% 97%, 50% 75%, 19% 97%, 30% 60%, 0 38%, 38% 35%)",
    Triangle: "polygon(50% 4%, 100% 94%, 0 94%)",
    Cross: "polygon(33% 0, 67% 0, 67% 33%, 100% 33%, 100% 67%, 67% 67%, 67% 100%, 33% 100%, 33% 67%, 0 67%, 0 33%, 33% 33%)",
    Moon: "path('M10 0A8 8 0 1 0 16 11A7 7 0 0 1 10 0Z')",
    Raindrop: "polygon(50% 0, 85% 55%, 78% 85%, 50% 100%, 22% 85%, 15% 55%)",
    Kite: "polygon(50% 0, 90% 35%, 50% 100%, 10% 35%)",
    Pentagon: "polygon(50% 0, 100% 40%, 80% 98%, 20% 98%, 0 40%)",
    UpsideDownHouse: "polygon(5% 0, 95% 0, 95% 55%, 50% 100%, 5% 55%)",
  };
  /** What the small pictures around the name mean, in words */
  const effects = $derived([beam && `${beam} beam`, icon && `${icon.color} ${icon.shape} on the map`, sound && "alert sound"].filter(Boolean).join(", "));
  const paint = (color: number[] | undefined, otherwise: string) => (color ? `rgb(${color[0]} ${color[1]} ${color[2]} / ${(color[3] ?? 255) / 255})` : otherwise);
</script>

<span class="drop">
  {#if beam}<i class="beam" style:--color={COLORS[beam] ?? "#fff"} title="{beam} beam" aria-hidden="true"></i>{/if}
  <span class="label" style:font-size="{size / 36}rem" style:color={paint(text ?? RARITY[rarity], "#ccc")} style:border-color={paint(border, "transparent")} style:background={paint(background, "#000000b0")}>{name}</span>
  {#if icon}<i class="icon" style:background={COLORS[icon.color] ?? "#fff"} style:clip-path={SHAPES[icon.shape] ?? SHAPES.Circle} title="{icon.color} {icon.shape} on the map" aria-hidden="true"></i>{/if}
  {#if sound}<span class="sound" title="Plays alert sound {sound.replace('.mp3', '')}" aria-hidden="true">♪</span>{/if}
  {#if effects}<span class="unseen">: {effects}</span>{/if}
</span>

<style>
  .drop { display: inline-flex; align-items: center; gap: 0.35rem; position: relative; }
  .label { padding: 0.12em 0.7em; border: 1px solid; font-family: var(--title); line-height: 1.25; white-space: nowrap; text-shadow: none; }
  .beam { width: 5px; align-self: stretch; margin: -7px 0 0; background: linear-gradient(#0000, var(--color)); box-shadow: 0 6px 8px -3px var(--color); }
  .icon { width: 16px; height: 16px; flex: none; }
  .sound { color: var(--muted); }
</style>
