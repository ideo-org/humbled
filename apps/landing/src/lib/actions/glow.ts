/**
 * Tracks cursor position relative to a `.glow-card` element for radial emerald hover luminescence.
 */
export function glow(node: HTMLElement) {
	function handleMove(event: PointerEvent) {
		const rect = node.getBoundingClientRect();
		node.style.setProperty('--mouse-x', `${event.clientX - rect.left}px`);
		node.style.setProperty('--mouse-y', `${event.clientY - rect.top}px`);
	}

	node.addEventListener('pointermove', handleMove);

	return {
		destroy() {
			node.removeEventListener('pointermove', handleMove);
		}
	};
}
