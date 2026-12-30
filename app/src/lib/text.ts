/** Path of Building colours text with ^7 or ^xRRGGBB. */
const PALETTE = ["#000", "#f33", "#3f3", "#55f", "#ff3", "#f3f", "#3ff", "inherit", "#b3b3b3", "#666"];

export interface Piece {
  text: string;
  color: string;
}

export function pieces(source: string): Piece[] {
  const out: Piece[] = [];
  let color = "inherit";
  let from = 0;
  for (const code of source.matchAll(/\^(?:x([0-9a-fA-F]{6})|(\d))/g)) {
    if (code.index > from) out.push({ text: source.slice(from, code.index), color });
    color = code[1] ? `#${code[1]}` : PALETTE[Number(code[2])];
    from = code.index + code[0].length;
  }
  if (from < source.length) out.push({ text: source.slice(from), color });
  return out;
}

export const plain = (source: string) => source.replace(/\^(?:x[0-9a-fA-F]{6}|\d)/g, "");

export function amount(value: number): string {
  if (Math.abs(value) >= 1000) return Math.round(value).toLocaleString("en");
  return String(Math.round(value * 100) / 100);
}

export const STAT_NAMES: Record<string, string> = {
  CombinedDPS: "Damage per second",
  FullDPS: "Full damage per second",
  AverageDamage: "Average damage",
  TotalEHP: "Effective hit pool",
  Life: "Life",
  EnergyShield: "Energy shield",
  Mana: "Mana",
  Spirit: "Spirit",
  SpiritUnreserved: "Free spirit",
  Armour: "Armour",
  Evasion: "Evasion",
  BlockChance: "Block chance",
  FireResist: "Fire resistance",
  ColdResist: "Cold resistance",
  LightningResist: "Lightning resistance",
  ChaosResist: "Chaos resistance",
  Str: "Strength",
  Dex: "Dexterity",
  Int: "Intelligence",
  MovementSpeedMod: "Movement speed",
  EffectiveMovementSpeedMod: "Movement speed",
  PhysicalMaximumHitTaken: "Largest physical hit survived",
  SecondMinimalMaximumHitTaken: "Weakest largest hit survived",
};

const HIDDEN = new Set(["ReqStr", "ReqDex", "ReqInt", "SecondMinimalMaximumHitTaken", "Accuracy"]);

export interface Change {
  name: string;
  from: number;
  to: number;
}

export function changes(before: Record<string, any> = {}, after: Record<string, any> = {}): Change[] {
  return Object.keys(after)
    .filter((key) => !HIDDEN.has(key) && typeof after[key] === "number" && typeof before[key] === "number" && Math.abs(after[key] - before[key]) > 0.005)
    .map((key) => ({ name: STAT_NAMES[key] ?? key.replace(/([a-z])([A-Z])/g, "$1 $2"), from: before[key], to: after[key] }));
}
