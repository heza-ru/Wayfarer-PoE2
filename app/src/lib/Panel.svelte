<script lang="ts">
  import type { Snippet } from "svelte";
  /** `reading`: only text, so the keyboard needs the panel itself to scroll it. `wide`: the panel takes the whole row. */
  let { title, reading = false, wide = false, children }: { title: string; reading?: boolean; wide?: boolean; children: Snippet } = $props();
</script>

<section aria-label={title} class={{ wide }}>
  <h2>{title}</h2>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="body" tabindex={reading ? 0 : undefined}>{@render children()}</div>
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    border: solid transparent;
    /* The spikes on the corners rise above the stone */
    border-width: 17px 3px 3px;
    border-image: url("../assets/ui/frame.webp") 190 250 80 260 fill / 72px 95px 30px 99px;
    background: linear-gradient(#0a0a09b8, #0a0a09e0) padding-box, url("../assets/ui/paper.webp") center / cover padding-box;
  }
  section.wide { grid-column: 1 / -1; }
  h2 { flex: none; height: 46px; line-height: 45px; padding: 0 78px; text-align: center; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  /* Long contents scroll inside the frame */
  .body { flex: 1; min-height: 0; overflow: auto; margin: 1.1rem 22px 20px; padding: 2px 6px; }
</style>
