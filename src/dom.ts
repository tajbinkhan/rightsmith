type Child = Node | string | false | null | undefined;
type Props = Record<string, string | number | boolean | ((event: any) => void) | undefined>;

/** Creates an element. Text always goes in as text, never as HTML. */
export function h<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  props: Props = {},
  ...children: Child[]
): HTMLElementTagNameMap[K] {
  const element = document.createElement(tag);
  for (const [name, value] of Object.entries(props)) {
    if (typeof value === "function") element.addEventListener(name.slice(2), value);
    else if (value === true) element.setAttribute(name, "");
    else if (value !== false && value !== undefined) element.setAttribute(name, String(value));
  }
  element.append(...children.filter((child): child is Node | string => !!child));
  return element;
}

const GLYPHS = {
  newFile: "M4 1.5h5L12.5 5v9.5h-8.500zM9 1.5V5h3.500M8.200 7.500v4.500M6 9.750h4.500",
  copyPath: "M6.500 9.500l3-3M7 4.500l1.500-1.500a2.800 2.800 0 0 1 4 4L11 8.500M9 11.500L7.500 13a2.800 2.800 0 0 1-4-4L5 7.500",
  copyName: "M5 3c1.500 0 3 .5 3 1.500v7c0 1-1.500 1.500-3 1.500M11 3c-1.500 0-3 .5-3 1.500M11 13c-1.500 0-3-.5-3-1.500",
  grip: "M6 4v.01M10 4v.01M6 8v.01M10 8v.01M6 12v.01M10 12v.01",
  remove: "M4.500 4.500l7 7M11.500 4.500l-7 7",
};
export type Glyph = keyof typeof GLYPHS;

export function glyph(name: Glyph): SVGSVGElement {
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg");
  svg.setAttribute("viewBox", "0 0 16 16");
  svg.setAttribute("class", `glyph glyph-${name}`);
  svg.setAttribute("aria-hidden", "true");
  const path = document.createElementNS(ns, "path");
  path.setAttribute("d", GLYPHS[name]);
  svg.append(path);
  return svg;
}

/** Swaps an element's children, keeping keyboard focus on the matching `data-key`. */
export function render(container: HTMLElement, ...children: Child[]) {
  const active = document.activeElement;
  const key = active instanceof HTMLElement && container.contains(active) ? active.dataset.key : undefined;
  container.replaceChildren(...children.filter((child): child is Node | string => !!child));
  if (key) container.querySelector<HTMLElement>(`[data-key="${CSS.escape(key)}"]`)?.focus();
}
