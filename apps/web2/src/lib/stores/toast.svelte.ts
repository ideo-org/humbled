export type ToastVariant = 'error' | 'success' | 'info';

export interface ToastItem {
	id: number;
	message: string;
	variant: ToastVariant;
}

let nextId = 1;
let items = $state<ToastItem[]>([]);

function add(message: string, variant: ToastVariant = 'info', durationMs = 4500) {
	const id = nextId++;
	items = [...items.slice(-3), { id, message, variant }];
	if (durationMs > 0 && typeof window !== 'undefined') {
		window.setTimeout(() => dismiss(id), durationMs);
	}
	return id;
}

function dismiss(id: number) {
	items = items.filter((t) => t.id !== id);
}

export const toast = {
	get items() {
		return items;
	},
	error(message: string, durationMs = 6000) {
		return add(message, 'error', durationMs);
	},
	success(message: string, durationMs = 3500) {
		return add(message, 'success', durationMs);
	},
	info(message: string, durationMs = 4000) {
		return add(message, 'info', durationMs);
	},
	dismiss
};
