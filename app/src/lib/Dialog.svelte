<script lang="ts">
  import type { Snippet } from "svelte";

  /** A window over the app. The browser keeps the keyboard inside it, and Escape closes it. */
  let { label, high = false, onclose, children }: { label: string; high?: boolean; onclose: () => void; children: Snippet } = $props();

  function show(dialog: HTMLDialogElement) {
    const before = document.activeElement;
    dialog.showModal();
    return () => before instanceof HTMLElement && before.isConnected && before.focus();
  }
</script>

<!-- A press outside it; the keyboard has Escape -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog class={{ high }} aria-label={label} {@attach show} {onclose} onclick={(e) => e.target === e.currentTarget && onclose()}>
  {@render children()}
</dialog>

<style>
  dialog { padding: 0; border: 0; background: none; color: inherit; max-width: none; max-height: none; overflow: visible; }
  dialog.high { margin-top: 12vh; }
  dialog::backdrop { background: #000b; }
</style>
