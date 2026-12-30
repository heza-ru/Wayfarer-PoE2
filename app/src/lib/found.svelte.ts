import { app } from "./state.svelte";

interface Found {
  reply: any;
  /** The build it was calculated for */
  build: unknown;
}

/** Upgrade searches take a while, so their results stay when another screen is opened. */
export const found = $state({ gear: null as Found | null, supports: null as Found | null, jewels: null as Found | null });

export const isCurrent = (result: Found | null) => result?.build === app.build;
