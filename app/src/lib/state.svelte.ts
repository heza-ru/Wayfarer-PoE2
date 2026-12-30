import { call, engine } from "./api";
import type { TreeState } from "./tree/types";

export type View = "start" | "character" | "passives" | "skills" | "settings" | "upgrades" | "loot" | "market" | "library" | "ai";

export const app = $state({
  view: "start" as View,
  /** The file name, or null for a build that was never saved */
  file: null as string | null,
  build: null as any,
  classes: [] as any[],
  items: [] as any[],
  equipment: { equipped: [] as any[], empty_slots: [] as string[] },
  skills: null as any,
  sidebar: null as any,
  findings: [] as any[],
  icons: {} as Record<string, string>,
  history: { undo: null as string | null, redo: null as string | null, state: 0 },
  /** The state of the build that is in the file; null when there is no file */
  savedState: 0 as number | null,
  get saved(): boolean {
    return this.savedState === this.history.state;
  },
  busy: "",
  notice: null as { text: string; bad: boolean } | null,
  palette: false,
  /** A search handed over by the command palette */
  search: { kind: "gem", query: "" },
  focusNode: null as number | null,
});

// The tree is large and replaced whole, so it is not made deeply reactive
let treeState = $state.raw<TreeState | null>(null);
export const tree = {
  get state() {
    return treeState;
  },
};

let noticeTimer: ReturnType<typeof setTimeout> | undefined;

/** A problem stays until it is closed or something else is tried. */
export function notify(text: string, bad = false) {
  clearTimeout(noticeTimer);
  app.notice = { text, bad };
  if (!bad) noticeTimer = setTimeout(() => (app.notice = null), 5000);
}

/** What went wrong, as a sentence. Addresses such as poe2wiki.net keep their small letter. */
export function reason(e: unknown): string {
  const text = e instanceof Error ? e.message : String(e);
  return /^[a-z'-]+[ ,]/.test(text) ? text[0].toUpperCase() + text.slice(1) : text;
}

/** Runs something that takes time, and shows any error to the user. */
export async function run<T>(label: string, task: () => Promise<T>): Promise<T | undefined> {
  if (app.busy) {
    notify(`Wait for "${app.busy}" to finish first.`);
    return undefined;
  }
  if (app.notice?.bad) app.notice = null;
  app.busy = label;
  try {
    return await task();
  } catch (e) {
    notify(reason(e), true);
    return undefined;
  } finally {
    app.busy = "";
  }
}

export async function loadClasses() {
  app.classes = (await engine("list_classes").catch(() => ({ classes: [] }))).classes;
}

export async function refresh() {
  const [build, items, equipment, skills, sidebar, check, tree, icons] = await Promise.all([
    engine("get_build"),
    engine("get_items"),
    engine("ai_items"),
    engine("get_skills"),
    engine("get_sidebar"),
    engine("sanity_check"),
    engine<TreeState>("get_tree_state"),
    call("icons"),
  ]);
  app.build = build;
  app.items = items.items;
  app.equipment = { equipped: equipment.equipped ?? [], empty_slots: equipment.empty_slots ?? [] };
  app.skills = skills;
  app.sidebar = sidebar;
  app.findings = check.findings.filter((f: any) => !f.ignored);
  app.icons = icons;
  treeState = tree;
}

/** These put a value in a fixed place, so several quick changes can all be kept. */
const VALUES = new Set(["set_gem", "set_config"]);
let last: { kind: string; done: Promise<unknown> } | null = null;

/** Like `run`, but waits for earlier changes of the same kind instead of refusing. */
async function inTurn<T>(kind: string, label: string, task: () => Promise<T>): Promise<T | undefined> {
  while (app.busy && last?.kind === kind) await last.done;
  if (app.busy) return run(label, task);
  const done = run(label, task);
  const mine = (last = { kind, done });
  const result = await done;
  if (last === mine) last = null;
  return result;
}

const change = <T>(method: string, label: string, task: () => Promise<T>) => (VALUES.has(method) ? inTurn("value", label, task) : run(label, task));

export const edit = (label: string, method: string, params: object = {}) =>
  change(method, label, async () => {
    app.history = await call("edit", { method, params, label });
    await refresh();
    return true;
  });

export const step = (direction: "undo" | "redo") =>
  inTurn("step", direction === "undo" ? "Undoing" : "Redoing", async () => {
    app.history = await call(direction);
    await refresh();
  });

/** Loads a build with `command` and shows it. */
export const load = (label: string, command: string, args: object, file: string | null = null) =>
  run(label, async () => {
    await call(command, args);
    app.history = { undo: null, redo: null, state: 0 };
    app.file = file;
    app.savedState = file === null ? null : 0;
    await refresh();
    app.view = "character";
    return true;
  });

export const save = (name: string, replace: boolean) =>
  run("Saving", async () => {
    app.file = (await call("save", { name, replace })).name;
    app.savedState = app.history.state;
    notify(replace ? "Saved. The previous version is kept as a backup." : `Saved as ${app.file}`);
    return true;
  });
