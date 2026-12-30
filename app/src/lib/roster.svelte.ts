import { call } from "./api";
import { facePicture } from "./pictures.svelte";
import { app, load, notify, reason } from "./state.svelte";

export interface SavedBuild {
  name: string;
  modified_unix: number;
  class?: string;
  level?: number;
}

/** The characters on the user's account and the builds in their folder */
export const roster = $state({
  signedIn: false,
  characters: null as any[] | null,
  /** Why the characters could not be read */
  problem: "",
  asking: false,
  /** The browser is open for the user to allow access */
  signing: false,
  builds: [] as SavedBuild[],
  /** The character the open build was imported from */
  current: null as string | null,
  keepSettings: false,
});

export async function loadBuilds() {
  roster.builds = (await call("builds").catch(() => ({ builds: [] }))).builds;
}

export async function loadCharacters() {
  if (roster.asking) return;
  roster.asking = true;
  roster.problem = "";
  try {
    const reply = await call("characters");
    roster.characters = [...(reply.characters ?? [])].sort((a, b) => b.level - a.level);
  } catch (e) {
    roster.problem = reason(e);
    roster.signedIn = (await call("account").catch(() => ({}))).signed_in ?? false;
  } finally {
    roster.asking = false;
  }
}

/** Reads what is not known yet. The account is only asked once, unless the user asks again. */
export async function loadRoster() {
  loadBuilds();
  roster.signedIn = (await call("account").catch(() => ({}))).signed_in ?? false;
  if (roster.signedIn && !roster.characters) await loadCharacters();
}

export async function signIn() {
  // This can take minutes, so the rest of the app stays usable
  roster.signing = true;
  try {
    roster.signedIn = (await call("sign_in")).signed_in;
  } catch (e) {
    notify(reason(e), true);
  } finally {
    roster.signing = false;
  }
  if (roster.signedIn) await loadCharacters();
}

export async function signOut() {
  await call("sign_out").catch((e) => notify(reason(e), true));
  roster.signedIn = false;
  roster.characters = null;
}

/** An import or shared build that was not touched can be opened again, so only real changes need a question. */
const mayLeave = () => app.saved || (app.file === null && app.history.state === 0) || confirm("The open build has unsaved changes. Open another one anyway?");

export async function openCharacter(character: any) {
  if (!mayLeave()) return;
  if (await load(`Importing ${character.name}`, "import", { character: character.name, keep_settings: roster.keepSettings && !!app.build })) roster.current = character.name;
}

export async function openOther(label: string, command: string, args: object, file: string | null = null) {
  if (!mayLeave()) return;
  if (await load(label, command, args, file)) roster.current = null;
}

export const openBuild = (name: string) => openOther(`Opening ${name}`, "open", { name }, name);

/** The portrait of a class or an ascendancy */
export function portrait(name: string | undefined): string | null {
  for (const c of app.classes) {
    if (c.name === name) return facePicture(name!);
    const found = c.ascendancies?.find((a: any) => a.name === name);
    if (found) return facePicture(found.internalId);
  }
  return null;
}
