<script lang="ts">
  import { engine } from "../lib/api";
  import Panel from "../lib/Panel.svelte";
  import { app, edit, notify, reason } from "../lib/state.svelte";

  let query = $state("");
  let options = $state<any[]>([]);

  const sections = $derived(Object.entries(Object.groupBy(options, (o) => o.section ?? "Other")) as [string, any[]][]);

  let chosen = $state("");
  const current = $derived(sections.find(([name]) => name === chosen) ?? sections[0]);

  $effect(() => {
    void app.build;
    const text = query.trim();
    let wanted = true;
    const timer = setTimeout(() => {
      engine("ai_config", text ? { query: text } : {}).then((reply) => wanted && (options = reply.options ?? []), (e) => notify(reason(e), true));
    }, 100);
    return () => {
      wanted = false;
      clearTimeout(timer);
    };
  });

  const set = (option: any, value: unknown) => edit(`Change ${option.label.replace(/:$/, "")}`, "set_config", { var: option.var, value });
  const shown = (option: any) => option.value ?? option.assumed;

  /** Changes a setting, and puts the old value back in the field when it is refused. */
  async function change(field: HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement, option: any, value: unknown) {
    if (await set(option, value)) return;
    if (field instanceof HTMLSelectElement) field.selectedIndex = option.choices.findIndex((c: any) => c.value === shown(option));
    else if (field.type === "checkbox") (field as HTMLInputElement).checked = !!shown(option);
    else field.value = String((field.type === "number" ? option.value : shown(option)) ?? "");
  }
</script>

<div class="board">
  <Panel title="Settings">
    <div class="stack">
      <input bind:value={query} placeholder="Search every setting" aria-label="Search settings" />
      <div class="names">
        {#each sections as [name, list] (name)}<button class="entry" aria-pressed={current?.[0] === name} onclick={() => (chosen = name)}><span>{name}</span><span class="muted">{list.length}</span></button>{/each}
      </div>
      <p class="muted">The damage and defence numbers assume these conditions. Only the ones that affect your build are listed.</p>
    </div>
  </Panel>
  <Panel title={current?.[0] ?? "Nothing found"}>
    {#if current}
      <div class="options">
        {#each current[1] as o (o.var)}
          <div class={["option", o.value !== undefined && "changed"]}>
            <label>
              <span>{o.label}{#if !o.affects_build}<em> (no effect on this build)</em>{/if}</span>
              {#if o.type === "check"}
                <input type="checkbox" checked={!!shown(o)} onchange={(e) => change(e.currentTarget, o, e.currentTarget.checked)} />
              {:else if o.choices}
                <select value={shown(o)} onchange={(e) => change(e.currentTarget, o, o.choices[e.currentTarget.selectedIndex].value)}>
                  {#each o.choices as c (c.value)}<option value={c.value}>{c.label ?? c.value}</option>{/each}
                </select>
              {:else if o.type === "text"}
                <textarea rows="3" value={shown(o) ?? ""} onchange={(e) => change(e.currentTarget, o, e.currentTarget.value || null)}></textarea>
              {:else}
                <input type="number" value={o.value ?? ""} placeholder={String(o.assumed ?? 0)} onchange={(e) => change(e.currentTarget, o, Number.isNaN(e.currentTarget.valueAsNumber) ? null : e.currentTarget.valueAsNumber)} />
              {/if}
            </label>
            {#if o.explanation}<p class="muted">{o.explanation}</p>{/if}
            {#if o.value !== undefined}<button class="link reset" aria-label="Back to default: {o.label}" onclick={() => set(o, null)}>Back to default</button>{/if}
          </div>
        {/each}
      </div>
    {:else}
      <p class="muted">No setting matches.</p>
    {/if}
  </Panel>
</div>

<style>
  .board { grid-template-columns: 330px minmax(0, 1fr); }
  .names { display: flex; flex-direction: column; gap: 0.3rem; }
  .names button { display: flex; justify-content: space-between; }
  .options { display: grid; grid-template-columns: repeat(auto-fill, minmax(360px, 1fr)); gap: 0.6rem; }
  .option { padding: 0.6rem 0.8rem; background: #0007; border: 1px solid var(--line-dim); border-left-width: 3px; }
  .option.changed { border-left-color: var(--gold); }
  .option p { white-space: pre-line; font-size: 0.92rem; }
  label { display: flex; justify-content: space-between; align-items: center; gap: 1rem; }
  select { max-width: 55%; }
  input[type="number"] { width: 6.5rem; }
  em { color: var(--muted); }
  .reset { min-height: 24px; color: var(--gold); font-size: 0.92rem; }
</style>
