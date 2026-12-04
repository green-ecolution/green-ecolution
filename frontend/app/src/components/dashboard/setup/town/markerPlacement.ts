/** Moves a scene marker onto its point of the stage; only a placed marker can be seen, focused or read out. */
export function placeMarker(node: HTMLElement, left: number, top: number) {
  node.style.transform = `translate(${left.toFixed(1)}px, ${top.toFixed(1)}px) translate(-50%, -100%)`
  node.style.visibility = 'visible'
  node.dataset.placed = 'true'
}
