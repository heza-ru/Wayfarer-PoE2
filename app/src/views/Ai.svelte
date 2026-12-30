<script lang="ts">
  import { call, engine } from "../lib/api";
  import Panel from "../lib/Panel.svelte";
  import { app, notify, run } from "../lib/state.svelte";

  const QUESTIONS = [
    "What should I fix first, and why?",
    "Which passives should I take next?",
    "What should I buy with a small budget?",
    "Explain how this build works, for a beginner.",
  ];

  let question = $state(QUESTIONS[0]);
  let text = $state("");

  $effect(() => {
    if (app.build) engine("ai_export").then((r) => (text = r.text), () => (text = ""));
  });

  const claude = () =>
    run("Opening Claude Desktop", async () => {
      await call("install_claude");
      notify("Choose Install in Claude Desktop");
    });

  type Client = "json" | "claude-code" | "codex";
  const copySetup = (client: Client) =>
    run("Copying", async () => {
      const { program, config } = await call("connector");
      const command: Record<Client, string> = {
        json: config,
        "claude-code": `claude mcp add --scope user poe2-connector -- "${program}"`,
        codex: `codex mcp add poe2-connector -- "${program}"`,
      };
      await navigator.clipboard.writeText(command[client]);
      notify(client === "json" ? "Copied. Paste it into the app's MCP settings." : "Copied. Paste it into a terminal.");
    });

  const copy = () =>
    run("Copying", async () => {
      const intro = "This is my Path of Exile 2 character, calculated by Path of Building. Base your answer on these numbers, and say so when you are not sure about a current game detail.";
      await navigator.clipboard.writeText(`${intro}\n\n${question}\n\n${text}`);
      notify("Copied. Paste it into any chatbot.");
    });
</script>

<div class="board">
  <Panel title="Copy for any chatbot">
    {#if app.build}
      <div class="stack">
        <p>Works with free ChatGPT, Claude, Gemini and others.</p>
        <div class="row wrap">{#each QUESTIONS as q (q)}<button class="chip" aria-pressed={question === q} onclick={() => (question = q)}>{q}</button>{/each}</div>
        <textarea rows="2" bind:value={question} aria-label="Your question"></textarea>
        <div><button class="main" disabled={!text} onclick={copy}>Copy question and build</button></div>
        <h3>What is copied</h3>
        <pre>{text}</pre>
      </div>
    {:else}
      <p>Open a build first.</p>
    {/if}
  </Panel>
  <Panel title="Connect an AI app">
    <div class="stack">
      <p>A connected app can look up game data and prices, open your saved builds and test changes with real calculations. Once you have signed in here, it can also load your characters. It cannot overwrite your builds, and it never sees your login.</p>
      <h3>Claude Desktop</h3>
      <div><button class="main" onclick={claude}>Add to Claude Desktop</button></div>
      <h3>Other apps on this computer</h3>
      <div class="row wrap">
        <button onclick={() => copySetup("json")}>Copy for Cursor</button>
        <button onclick={() => copySetup("claude-code")}>Copy for Claude Code</button>
        <button onclick={() => copySetup("codex")}>Copy for Codex</button>
      </div>
      <h3>ChatGPT and Claude on the web</h3>
      <p>These need the connector to have an internet address, which is not set up yet. Until then, use the copy button.</p>
    </div>
  </Panel>
</div>

<style>
  .board { grid-template-columns: minmax(0, 1.3fr) minmax(0, 1fr); }
  textarea { width: 100%; }
  pre { white-space: pre-wrap; font: 0.9rem/1.4 var(--body); background: #000a; padding: 0.8rem; margin: 0; overflow-wrap: anywhere; }
</style>
