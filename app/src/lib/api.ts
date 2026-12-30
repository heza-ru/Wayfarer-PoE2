import { convertFileSrc, invoke, isTauri } from "@tauri-apps/api/core";

/** Runs a command in the backend: the desktop app, or the test server when opened in a browser. */
export async function call<T = any>(command: string, args: object = {}): Promise<T> {
  if (isTauri()) {
    try {
      return await invoke<T>("call", { command, args });
    } catch (e) {
      throw new Error(String(e));
    }
  }
  const reply = await (await fetch(`/api/${command}`, { method: "POST", body: JSON.stringify(args) })).json();
  if (reply.error) throw new Error(reply.error);
  return reply.ok;
}

export const engine = <T = any>(method: string, params: object = {}) => call<T>("engine", { method, params });

export const assetUrl = (path: string) => (isTauri() ? convertFileSrc(path, "poe") : `/asset/${path}`);
