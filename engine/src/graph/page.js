"use strict";
{
  // For each node its place in the text and what is said of it; for each wire its two ends.
  const { nodes, wires } = JSON.parse(document.getElementById("places").textContent);
  const graph = document.getElementById("graph");
  const picture = graph.querySelector("svg");
  const pane = document.getElementById("text");
  const text = pane.querySelector(".text").firstChild;
  const said = document.getElementById("said");
  const nothing = said.textContent;
  const wide = picture.viewBox.baseVal.width;
  const high = picture.viewBox.baseVal.height;
  let scale = 1;

  // How large the picture is shown; the point stays where it is on the screen.
  const show = (to, x = graph.clientWidth / 2, y = graph.clientHeight / 2) => {
    const next = Math.min(4, Math.max(0.05, to));
    const [left, top] = [(graph.scrollLeft + x) / scale, (graph.scrollTop + y) / scale];
    scale = next;
    picture.setAttribute("width", wide * scale);
    picture.setAttribute("height", high * scale);
    graph.scrollTo(left * scale - x, top * scale - y);
  };
  const fit = () => Math.min(graph.clientWidth / wide, graph.clientHeight / high);
  const press = { less: () => show(scale / 1.25), more: () => show(scale * 1.25), whole: () => show(fit()), one: () => show(1) };
  for (const [name, does] of Object.entries(press)) {
    document.getElementById(name).addEventListener("click", does);
  }
  graph.addEventListener("wheel", (event) => {
    if (event.ctrlKey || event.metaKey) {
      event.preventDefault();
      const at = graph.getBoundingClientRect();
      show(scale * Math.exp(-event.deltaY / 300), event.clientX - at.left, event.clientY - at.top);
    }
  }, { passive: false });

  // The wires that lead to a node and away from it. One that goes through the edge of a region goes on
  // beyond it: both pieces have that end.
  const wiresAt = (node) => {
    const [lit, todo] = [new Set(), []];
    const isOf = (end) => end.split(/[oit]/)[0] === `${node}`;
    wires.forEach(([from, to], k) => {
      if (isOf(to) && !to.endsWith("o")) {
        todo.push([k, 0]);
      }
      if (isOf(from) && from.endsWith("o")) {
        todo.push([k, 1]);
      }
    });
    while (todo.length) {
      const [k, side] = todo.pop();
      lit.add(k);
      const end = wires[k][side];
      if (end.includes("t")) {
        wires.forEach((ends, other) => ends[1 - side] === end && todo.push([other, side]));
      }
    }
    return lit;
  };

  const choose = (node, from) => {
    picture.querySelectorAll(".on").forEach((of) => of.classList.remove("on"));
    globalThis.CSS?.highlights?.delete("on");
    said.textContent = node === undefined ? nothing : nodes[node].says;
    if (node === undefined) {
      return;
    }
    const box = document.getElementById(`n${node}`);
    box.classList.add("on");
    wiresAt(node).forEach((k) => document.getElementById(`w${k}`)?.classList.add("on"));
    const { from: begins, to: ends } = nodes[node];
    const range = document.createRange();
    if (text && ends > begins) {
      range.setStart(text, begins);
      range.setEnd(text, ends);
      globalThis.CSS?.highlights?.set("on", new Highlight(range));
    }
    // The other side comes into view, and the side the hand is on stays.
    if (from === "graph" && text) {
      const [at, seen] = [range.getBoundingClientRect(), pane.getBoundingClientRect()];
      if (at.top < seen.top || at.bottom > seen.bottom) {
        const room = Math.max(24, (seen.height - at.height) / 2);
        pane.scrollBy({ top: at.top - seen.top - room, behavior: "smooth" });
      }
    }
    if (from === "text") {
      const [at, seen] = [box.querySelector(".box").getBoundingClientRect(), graph.getBoundingClientRect()];
      const middle = (low, size, all) => low - Math.max(24, (all - size) / 2);
      if (at.left < seen.left || at.right > seen.right || at.top < seen.top || at.bottom > seen.bottom) {
        graph.scrollBy({
          left: middle(at.left - seen.left, at.width, seen.width),
          top: middle(at.top - seen.top, at.height, seen.height),
          behavior: "smooth",
        });
      }
    }
  };

  // With the mouse the picture is drawn along; a finger scrolls it by itself.
  let held;
  graph.addEventListener("pointerdown", (event) => {
    if (event.pointerType === "mouse" && event.button === 0) {
      held = { x: event.clientX, y: event.clientY, left: graph.scrollLeft, top: graph.scrollTop, moved: false };
    }
  });
  addEventListener("pointermove", (event) => {
    if (held) {
      const [x, y] = [event.clientX - held.x, event.clientY - held.y];
      held.moved ||= Math.hypot(x, y) > 4;
      if (held.moved) {
        graph.classList.add("moves");
        graph.scrollTo(held.left - x, held.top - y);
      }
    }
  });
  let moved = false;
  addEventListener("pointerup", () => {
    moved = held?.moved ?? false;
    held = undefined;
    graph.classList.remove("moves");
  });
  graph.addEventListener("click", (event) => {
    if (!moved) {
      const node = event.target.closest(".n:not(.main)");
      choose(node ? Number(node.id.slice(1)) : undefined, "graph");
    }
  });

  // The innermost node around a place in the text; of two as long, the one that stands inside.
  const around = (place) => {
    let best;
    nodes.forEach(({ from, to }, node) => {
      const smaller = best === undefined || to - from <= nodes[best].to - nodes[best].from;
      if (from <= place && place <= to && from < to && smaller) {
        best = node;
      }
    });
    return best;
  };
  pane.addEventListener("click", ({ clientX, clientY }) => {
    const at = document.caretPositionFromPoint?.(clientX, clientY);
    const range = at ? undefined : document.caretRangeFromPoint?.(clientX, clientY);
    const [of, place] = at ? [at.offsetNode, at.offset] : [range?.startContainer, range?.startOffset];
    if (of === text && getSelection().isCollapsed) {
      choose(around(place), "text");
    }
  });
  addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      choose();
    }
  });

  // At first as wide as there is room, but no smaller than can be read.
  show(Math.min(1, Math.max(0.6, graph.clientWidth / wide)), 0, 0);
}
