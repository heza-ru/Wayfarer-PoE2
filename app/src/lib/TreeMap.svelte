<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { assetUrl, engine } from "./api";
  import { app, tree } from "./state.svelte";
  import { weaponSetMap } from "./tree/art";
  import { AssetStore } from "./tree/assets";
  import { DrawList, TreeGL } from "./tree/gl";
  import { NodeIndex, parseTree, withAscendancyOnHub, withHiddenNodes, type TNode, type TreeModel } from "./tree/model";
  import { EDGE_INDEX, EDGE_ORDER, edgeDim, edgeState, glBelow, glEdges, glMarks, glNodes, NO_IDS, type Scene } from "./tree/scene";
  import type { WeaponSet, WeaponSetMode } from "./tree/types";

  let { marked, mode, onpick }: { marked: Set<number>; mode: WeaponSetMode; onpick: (node: TNode, allocated: boolean) => void } = $props();

  let host = $state() as HTMLDivElement;
  let canvas: HTMLCanvasElement;
  let gl: TreeGL | null = null;
  let store: AssetStore | null = null;
  let base = $state.raw<TreeModel | null>(null);
  let failed = $state("");
  let tip = $state<{ node: TNode; x: number; y: number; cost: number | null } | null>(null);
  let path = $state.raw<Set<number>>(NO_IDS);
  let loaded = $state(0);
  let focused = $state<number | null>(null);
  /** The tree is being walked with the arrow keys, so passives are read out */
  let walking = $state(false);

  let cx = 0;
  let cy = 0;
  let scale = 0.05;
  let frame = 0;
  let placed = false;

  const model = $derived.by(() => {
    const state = tree.state;
    if (!base || !state) return null;
    const chosen = state.ascendClassName === "None" ? null : state.ascendClassName;
    return withHiddenNodes(withAscendancyOnHub(base, chosen), state.hiddenNodes);
  });
  const index = $derived(model && new NodeIndex(model.nodes.values()));

  const view = $derived.by((): Scene | null => {
    const state = tree.state;
    if (!model || !state) return null;
    const ascendancy = state.ascendClassName === "None" ? null : state.ascendClassName;
    return {
      alloc: new Set(state.allocatedNodes),
      granted: new Map(state.grantedNodes.map((n) => [n.id, n])),
      ws: weaponSetMap(state),
      mode,
      ov: state.overrides,
      ovAny: Object.keys(state.overrides).length > 0,
      sockets: new Map(state.sockets.map((s) => [s.nodeId, s])),
      coinLit: NO_IDS,
      asc: ascendancy,
      ascNodes: model.classes.flatMap((c) => c.ascendancies).find((a) => a.name === ascendancy)?.id ?? null,
      cls: state.className,
      hover: null,
      path: NO_IDS,
      dep: NO_IDS,
      reveal: NO_IDS,
      match: NO_IDS,
      cmp: null,
      heat: null,
      radii: [],
      keystoneRadii: [],
      unalloc: 1,
    };
  });

  function schedule() {
    frame ||= requestAnimationFrame(() => {
      frame = 0;
      if (!gl) return;
      const [w, h] = [host.clientWidth, host.clientHeight];
      if (w && h && gl.draw({ cx, cy, scale, w, h, dpr: devicePixelRatio }, [0.03, 0.025, 0.02, 1])) schedule();
    });
  }

  // The canvas and the engine's tree state are outside Svelte, so they are kept in step here
  $effect(() => {
    void loaded;
    if (!model || !view || !gl || !store) return;
    gl.setModel(model);
    gl.set("below", glBelow(model, store, view));
    gl.set("nodes", glNodes(model, store, view));
    if (!placed) {
      placed = true;
      fit(model);
    }
    schedule();
  });

  $effect(() => {
    void loaded;
    if (!model || !gl) return;
    const nodes = [...marked, ...(focused === null ? [] : [focused])].flatMap((id) => model.nodes.get(id) ?? []).filter((n) => !n.hidden);
    gl.set("marks", nodes.length ? glMarks([{ nodes, color: "#ffe9a0", pad: 6, width: 2, dash: false }]) : null);
    schedule();
  });

  $effect(() => {
    if (!model || !view || !gl || !store) return;
    const hovered = tip?.node;
    if (!hovered) {
      gl.set("hoverBelow", null);
      gl.set("hoverNodes", null);
      return schedule();
    }
    const s: Scene = { ...view, hover: hovered, path };
    const buckets: number[][] = Array.from({ length: EDGE_ORDER.length * 2 }, () => []);
    if (path.size) {
      model.edges.forEach((edge, i) => {
        if (!path.has(edge.a) && !path.has(edge.b)) return;
        const line = edgeState(model.nodes.get(edge.a)!, model.nodes.get(edge.b)!, s);
        if (line !== "Normal") buckets[EDGE_INDEX[line] * 2 + (edgeDim(edge, s) ? 1 : 0)].push(i);
      });
    }
    const lines = new DrawList();
    glEdges(lines.layer(), buckets);
    gl.set("hoverBelow", lines);
    gl.set("hoverNodes", glNodes(model, store, s, new Set([...path, hovered.id])));
    schedule();
  });

  $effect(() => {
    const id = app.focusNode;
    if (id === null || !model) return;
    const node = model.nodes.get(id);
    untrack(() => {
      app.focusNode = null;
      if (!node || node.hidden) return;
      focused = id;
      [cx, cy, scale] = [node.x, node.y, Math.max(scale, 0.3)];
      schedule();
    });
  });

  function fit(M: TreeModel) {
    // Opens on the part of the tree the character uses
    const own = tree.state!.allocatedNodes.flatMap((id) => M.nodes.get(id) ?? []);
    const start = M.nodes.get(M.classStart.get(tree.state!.className) ?? -1);
    const nodes = start ? [...own, start] : own;
    if (!nodes.length) return;
    const xs = nodes.map((n) => n.x);
    const ys = nodes.map((n) => n.y);
    const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
    cx = (x0 + x1) / 2;
    cy = (y0 + y1) / 2;
    scale = Math.min(0.3, host.clientWidth / (x1 - x0 + 2500), host.clientHeight / (y1 - y0 + 2500));
  }

  export function overview() {
    if (!model) return;
    const { minX, minY, maxX, maxY } = model.bounds;
    [cx, cy] = [(minX + maxX) / 2, (minY + maxY) / 2];
    scale = Math.min(host.clientWidth / (maxX - minX), host.clientHeight / (maxY - minY));
    schedule();
  }

  function zoom(px: number, py: number, factor: number) {
    const next = Math.min(1.5, Math.max(0.012, scale * factor));
    cx += (px - host.clientWidth / 2) * (1 / scale - 1 / next);
    cy += (py - host.clientHeight / 2) * (1 / scale - 1 / next);
    scale = next;
    schedule();
  }

  let press: { x: number; y: number; cx: number; cy: number; moved: boolean } | null = null;
  let asking = 0;

  function hover(x: number, y: number) {
    const node = index?.nearest(cx + (x - host.clientWidth / 2) / scale, cy + (y - host.clientHeight / 2) / scale) ?? null;
    if (node?.id === tip?.node.id) return;
    walking = false;
    show(node, x, y);
  }

  function show(node: TNode | null, x: number, y: number) {
    path = NO_IDS;
    tip = node && { node, x, y, cost: null };
    if (node) focused = null;
    ask();
  }

  /** What the passive would cost, and the way to it */
  function ask() {
    const turn = ++asking;
    const node = tip?.node;
    if (!node) return;
    engine("node_path", { id: node.id, weaponSet: mode || undefined })
      .then((found) => {
        if (turn !== asking || !tip) return;
        tip.cost = found.allocated ? null : found.path.length ? found.cost : null;
        path = found.allocated ? NO_IDS : new Set(found.path);
      })
      .catch(() => {});
  }

  // Taking a passive changes the cost of the one pointed at
  $effect(() => {
    void tree.state;
    untrack(ask);
  });

  /** Goes to the closest passive in a direction. */
  function walk(dx: number, dy: number) {
    if (!model) return;
    const from = tip?.node ?? (focused === null ? undefined : model.nodes.get(focused)) ?? { x: cx, y: cy };
    let next: TNode | null = null;
    let least = Infinity;
    for (const node of model.nodes.values()) {
      if (node.r <= 0 || node.hidden || node === from) continue;
      const along = (node.x - from.x) * dx + (node.y - from.y) * dy;
      const across = Math.abs((node.x - from.x) * dy - (node.y - from.y) * dx);
      if (along <= 0 || across > along || along + across * 2 >= least) continue;
      least = along + across * 2;
      next = node;
    }
    if (!next) return;
    walking = true;
    [cx, cy, scale] = [next.x, next.y, Math.max(scale, 0.15)];
    show(next, host.clientWidth / 2, host.clientHeight / 2);
    schedule();
  }

  function pickTip() {
    if (tip) onpick(tip.node, tree.state!.allocatedNodes.includes(tip.node.id));
  }

  const at = (e: PointerEvent | WheelEvent) => {
    const box = host.getBoundingClientRect();
    return [e.clientX - box.left, e.clientY - box.top] as const;
  };

  function down(e: PointerEvent) {
    if (e.button !== 0) return;
    const [x, y] = at(e);
    canvas.setPointerCapture(e.pointerId);
    press = { x, y, cx, cy, moved: false };
  }

  function move(e: PointerEvent) {
    const [x, y] = at(e);
    if (!press) return hover(x, y);
    press.moved ||= Math.hypot(x - press.x, y - press.y) > 4;
    if (!press.moved) return;
    tip = null;
    cx = press.cx - (x - press.x) / scale;
    cy = press.cy - (y - press.y) / scale;
    schedule();
  }

  function up() {
    const click = press && !press.moved;
    press = null;
    if (click) pickTip();
  }

  function wheel(e: WheelEvent) {
    e.preventDefault();
    const [x, y] = at(e);
    zoom(x, y, Math.exp(-e.deltaY * (e.deltaMode ? 0.05 : 0.0015)));
  }

  function keys(e: KeyboardEvent) {
    if (e.ctrlKey || e.altKey) return;
    if (e.key === "+" || e.key === "=") zoom(host.clientWidth / 2, host.clientHeight / 2, 1.3);
    else if (e.key === "-") zoom(host.clientWidth / 2, host.clientHeight / 2, 0.77);
    else if (e.key === "ArrowLeft") walk(-1, 0);
    else if (e.key === "ArrowRight") walk(1, 0);
    else if (e.key === "ArrowUp") walk(0, -1);
    else if (e.key === "ArrowDown") walk(0, 1);
    else if ((e.key === "Enter" || e.key === " ") && !e.repeat) pickTip();
    else if (e.key === "Escape") show(null, 0, 0);
    else return;
    e.preventDefault();
    schedule();
  }

  onMount(() => {
    const version = tree.state?.treeVersion ?? "1_0";
    let gone = false;
    const resize = new ResizeObserver(() => {
      canvas.width = Math.max(1, Math.round(host.clientWidth * devicePixelRatio));
      canvas.height = Math.max(1, Math.round(host.clientHeight * devicePixelRatio));
      schedule();
    });
    resize.observe(host);
    (async () => {
      const [reply, assets] = await Promise.all([fetch(assetUrl(`TreeData/${version}/tree.json`)), AssetStore.load(version)]);
      if (gone) return;
      if (!reply.ok || !assets) {
        failed = `There is no artwork for the passive tree of version ${version.replace("_", ".")}.`;
        return;
      }
      store = assets;
      assets.subscribe(schedule);
      gl = TreeGL.create(canvas, (file, fmax, maxDim) => assets.sheet(file, fmax, maxDim), () => (failed = "The graphics driver restarted. Open this page again."), true);
      if (!gl) failed = "This computer's graphics driver cannot draw the passive tree.";
      base = parseTree(version, await reply.text());
      loaded++;
    })().catch((e) => (failed = `The passive tree could not be loaded: ${e.message}`));
    return () => {
      gone = true;
      resize.disconnect();
      cancelAnimationFrame(frame);
      gl?.destroy();
      store?.dispose();
    };
  });

  const stats = $derived(tip ? (tree.state?.overrides[String(tip.node.id)]?.stats ?? tip.node.stats) : []);
  const title = $derived(tip ? (tree.state?.overrides[String(tip.node.id)]?.name ?? tip.node.name) : "");
  const plate = $derived.by(() => {
    if (!tip) return "normal";
    if (tip.node.asc) return "ascendancy";
    return tip.node.kind === "notable" || tip.node.kind === "keystone" ? tip.node.kind : tip.node.kind === "socket" ? "jewel" : "normal";
  });
  const taken = $derived(!!tip && !!tree.state?.allocatedNodes.includes(tip.node.id));
  const verb = $derived(walking ? "Press Enter" : "Click");
  const setNumber = $derived(tip && tree.state ? (weaponSetMap(tree.state).get(tip.node.id) as WeaponSet | undefined) : undefined);
</script>

<div class="host" bind:this={host}>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_interactive_element_to_noninteractive_role -->
  <canvas bind:this={canvas} tabindex="0" role="application" aria-label="Passive tree. Arrow keys go from passive to passive, Enter takes or removes one, plus and minus zoom." onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={() => (press = null)} onpointerleave={() => !press && ((tip = null), (path = NO_IDS))} onwheel={wheel} onkeydown={keys}></canvas>
  {#if failed}<p class="failed">{failed}</p>{/if}
  {#if tip}
    <div class="tip" style:left="{Math.min(tip.x + 18, host.clientWidth - 390)}px" style:top="{Math.min(tip.y + 18, host.clientHeight - 220)}px">
      <h3>
        <img src={assetUrl(`Assets/${plate}passiveheaderleft.png`)} alt="" />
        <span style:background-image="url({assetUrl(`Assets/${plate}passiveheadermiddle.png`)})">{title}</span>
        <img src={assetUrl(`Assets/${plate}passiveheaderright.png`)} alt="" />
      </h3>
      {#each stats as line, i (i)}<p class="mod">{line}</p>{/each}
      {#if tip.node.reminder}<p class="muted">{tip.node.reminder.join(" ")}</p>{/if}
      <p class="muted">
        {#if taken}Taken{setNumber ? ` for weapon set ${setNumber}` : ""}. {verb} to remove.
        {:else if tip.cost === 0}Quest reward. Costs no points.
        {:else if tip.cost}{tip.cost} {tip.cost === 1 ? "point" : "points"} away. {verb} to take.{/if}
      </p>
    </div>
  {/if}
  <p class="unseen" aria-live="polite">
    {#if walking && tip}<span>{title}. {stats.join(". ")}.</span> <span>{taken ? "Taken" : tip.cost ? `${tip.cost} ${tip.cost === 1 ? "point" : "points"} away` : ""}</span>{/if}
  </p>
</div>

<style>
  .host { position: relative; height: 100%; overflow: hidden; background: #070808; }
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; touch-action: none; cursor: grab; }
  canvas:focus-visible { outline-offset: -2px; }
  canvas:active { cursor: grabbing; }
  .tip { position: absolute; width: 370px; padding-bottom: 0.7rem; pointer-events: none; background: #000000e0; box-shadow: 0 4px 18px #000; text-align: center; font: 1.05rem/1.35 var(--title); }
  .tip p { padding: 0 1rem; }
  h3 { display: flex; height: 44px; margin-bottom: 0.5rem; font-size: 1.2rem; }
  h3 img { height: 100%; }
  h3 span { flex: 1; min-width: 0; background-size: auto 100%; line-height: 44px; white-space: nowrap; }
  .failed { position: absolute; inset: 40% 0 auto; text-align: center; }
</style>
