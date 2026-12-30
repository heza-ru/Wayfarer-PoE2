import { call } from "./api";
import { app, notify, reason, run } from "./state.svelte";

export type Base = { kind: "neversink"; level: number; style: string } | { kind: "file"; id: string };

export interface Rule {
  hide: boolean;
  items: string[];
  classes: string[];
  rarity: string[];
  min_level: number;
  min_stack: number;
  look: string;
  sound: number;
  beam: boolean;
  icon: boolean;
}

export interface Recipe {
  name: string;
  base: Base;
  rules: Rule[];
  min_gold: number;
  volume: number;
  version: string;
}

export interface Saved {
  id: string;
  name: string;
  synced: boolean;
  ours: boolean;
  version: string | null;
  neversink: boolean;
  in_use: boolean;
}

export interface Look {
  id: string;
  name: string;
  size: number;
  text: number[];
  border: number[];
  background: number[];
  sound: number;
}

const fresh = (name = "My filter"): Recipe => ({ name, base: { kind: "neversink", level: 2, style: "DEFAULT" }, rules: [], min_gold: 0, volume: 100, version: "" });

function draft(): Recipe {
  try {
    return { ...fresh(), ...JSON.parse(localStorage.getItem("loot-draft") ?? "{}") };
  } catch {
    return fresh();
  }
}

/** The filter being made. It outlives the screen, and is kept as a draft between runs. */
export const loot = $state({
  recipe: draft(),
  folder: "",
  found: true,
  filters: [] as Saved[],
  looks: [] as Look[],
  styles: [] as string[],
  license: "",
  release: null as { version: string; published: string; offline?: boolean } | null,
  /** The filter as it was saved or opened, to notice changes */
  kept: localStorage.getItem("loot-kept") ?? JSON.stringify(fresh()),
  /** The name of the saved filter being changed, or nothing for a new one */
  opened: localStorage.getItem("loot-opened") ?? "",
  justSaved: false,
});

export async function loadFilters() {
  try {
    const list = await call("filters");
    Object.assign(loot, { folder: list.folder, found: list.found, filters: list.filters, looks: list.looks, styles: list.styles, license: list.license });
  } catch (e) {
    notify(reason(e), true);
  }
  // Without it, the preview tells what is wrong
  loot.release = await call("filter_release").catch(() => null);
}

export const isChanged = () => JSON.stringify(loot.recipe) !== loot.kept;

const mayLeave = () => !isChanged() || confirm("This loot filter has changes that are not saved. Leave them behind?");

function keep(opened: string) {
  loot.kept = JSON.stringify(loot.recipe);
  loot.opened = opened;
  localStorage.setItem("loot-kept", loot.kept);
  localStorage.setItem("loot-opened", opened);
}

const existing = (name: string) => loot.filters.find((f) => f.ours && f.id.toLowerCase() === `${name.trim().toLowerCase()}.filter`);

export function newFilter() {
  if (!mayLeave()) return;
  let name = "My filter";
  for (let n = 2; existing(name); n++) name = `My filter ${n}`;
  loot.recipe = fresh(name);
  loot.justSaved = false;
  keep("");
}

export function openFilter(id: string) {
  if (!mayLeave()) return;
  return run("Opening the filter", async () => {
    loot.recipe = { ...fresh(), ...(await call("filter_open", { id })) };
    loot.justSaved = false;
    keep(loot.recipe.name);
  });
}

export function saveFilter() {
  const { name } = loot.recipe;
  if (existing(name) && name.trim() !== loot.opened && !confirm(`Replace your filter "${name.trim()}"? The old one is kept as a backup.`)) return;
  return run("Saving the filter", async () => {
    const { recipe } = await call("filter_save", { recipe: loot.recipe });
    [loot.recipe.name, loot.recipe.version] = [recipe.name, recipe.version];
    keep(recipe.name);
    loot.justSaved = true;
    loot.filters = (await call("filters")).filters;
  });
}

export function addRule(part: Partial<Rule>) {
  const look = part.look ?? "useful";
  loot.recipe.rules.unshift({ hide: false, items: [], classes: [], rarity: [], min_level: 0, min_stack: 0, sound: loot.looks.find((l) => l.id === look)?.sound ?? 0, beam: true, icon: true, ...part, look });
}

/** The filter's class names for what the open build wears */
export function buildClasses(known: string[]): string[] {
  const plural: Record<string, string> = { Focus: "Foci", Staff: "Staves", Quarterstaff: "Quarterstaves", Boots: "Boots", Gloves: "Gloves", "Body Armour": "Body Armours" };
  const worn = app.items.filter((item) => item.equippedSlot && item.type !== "Flask" && item.type !== "Charm" && item.type !== "Jewel").map((item) => plural[item.type] ?? `${item.type}s`);
  return [...new Set(worn)].filter((name) => known.includes(name));
}
