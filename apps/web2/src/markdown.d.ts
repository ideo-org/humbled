declare module '*.md' {
	const component: import('svelte').Component;
	export default component;
}

declare module '$root/*' {
	const component: import('svelte').Component;
	export default component;
}
