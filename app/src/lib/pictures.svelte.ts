import { assetUrl } from "./api";

type Kind = "items" | "skills" | "banners";

/** Which file has the picture for a name. Made by scripts/game_art.py. */
let index = $state.raw<Record<Kind, Record<string, string>>>({ items: {}, skills: {}, banners: {} });

fetch(assetUrl("game/pictures.json"))
  .then(async (reply) => {
    if (reply.ok) index = await reply.json();
  })
  .catch(() => console.warn("The game's pictures are missing"));

function find(kind: Kind, name: string): string | null {
  const file = index[kind][name];
  return file ? assetUrl(`game/${kind}/${file}.webp`) : null;
}

export const skillPicture = (name: string) => find("skills", name);
export const skillBanner = (name: string) => find("banners", name);

/** The picture of a unique by its own name, or of the item's type. */
export const itemPicture = (name: string, base = "") => find("items", name.split(", ")[0]) ?? find("items", base);

export const facePicture = (id: string) => assetUrl(`game/faces/${id}.webp`);
export const classPicture = (name: string, chosen: boolean) => assetUrl(`game/classes/${name}${chosen ? "-on" : ""}.webp`);
