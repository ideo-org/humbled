import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { execSync } from 'node:child_process';
import { svelteDevtools } from '@sveltejs/vite-devtools-svelte';
import { link_check } from '@mdsvex/plugin-link-check';
import { page_data } from '@mdsvex/plugin-page-data';
import { numbering } from '@mdsvex/plugin-numbering';
import { citations } from '@mdsvex/plugin-citations';
import { references } from '@mdsvex/plugin-references';
import { external_links } from '@mdsvex/plugin-external-links';
import { toc } from '@mdsvex/plugin-toc';
import { anchors } from '@mdsvex/plugin-anchors';
import { figures } from '@mdsvex/plugin-figures';
import { embeds } from '@mdsvex/plugin-embeds';
import { diagram } from '@mdsvex/plugin-diagram';
import { code_blocks } from '@mdsvex/plugin-code-blocks';
import { emoji } from '@mdsvex/plugin-emoji';
import { tabs } from '@mdsvex/plugin-tabs';
import { steps } from '@mdsvex/plugin-steps';
import { elements } from '@mdsvex/plugin-elements';
import { callouts } from '@mdsvex/plugin-callouts';
import { mdsvex } from 'mdsvex';
import tailwindcss from '@tailwindcss/vite';
import { enhancedImages } from '@sveltejs/enhanced-img';
import staticAdapter from '@sveltejs/adapter-static';
import cloudflareAdapter from '@sveltejs/adapter-cloudflare';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

export default defineConfig(({ mode }) => {
	const isCloudflare =
		mode === 'cloudflare' ||
		process.env.ADAPTER === 'cloudflare' ||
		Boolean(process.env.CF_PAGES);

	const adapter = isCloudflare
		? cloudflareAdapter()
		: staticAdapter({ fallback: 'index.html', strict: false });

	const rootDir = path.resolve(fileURLToPath(new URL('.', import.meta.url)), '../..');
	const rootDocsDir = path.join(rootDir, 'docs');

	// Get git-describe version at build time
	function getGitVersion(): string {
		try {
			return execSync('git describe --tags --always --dirty', { cwd: rootDir, encoding: 'utf-8' }).trim();
		} catch {
			return 'unknown';
		}
	}
	const appVersion = getGitVersion();

	function escapeSvelteBracesInMath(source: string): string {
		// Prevent Svelte's template parser from treating LaTeX `{...}` inside $...$ / $$...$$ as JS expressions
		return source
			.replace(/\$\$([\s\S]*?)\$\$/g, (_, expr: string) => {
				const safe = expr.replace(/\{/g, '&#123;').replace(/\}/g, '&#125;');
				return `$$${safe}$$`;
			})
			.replace(/(?<!\$)\$(?!\$)([^$\n]+?)\$(?!\$)/g, (_, expr: string) => {
				const safe = expr.replace(/\{/g, '&#123;').replace(/\}/g, '&#125;');
				return `$${safe}$`;
			})
			.replace(/\(1p-whitepaper\.pdf\)/g, '(/docs/1p-whitepaper.pdf)');
	}

	return {
		define: {
			__APP_VERSION__: JSON.stringify(appVersion)
		},
		resolve: {
			alias: {
				$root: rootDir
			}
		},
		plugins: [
			{
				name: 'humbled-root-md-sanitize',
				enforce: 'pre' as const,
				transform(code: string, id: string) {
					const cleanId = id.split('?')[0];
					if (
						cleanId.endsWith('.md') &&
						(path.resolve(cleanId).startsWith(rootDocsDir) ||
							path.resolve(cleanId) === path.join(rootDir, 'MOTIVATION.md'))
					) {
						return { code: escapeSvelteBracesInMath(code), map: null };
					}
					return null;
				}
			},
			svelteDevtools(),
			mdsvex({
				extensions: ['.svx', '.md'],
				heading_ids: true,
				unwrap_images: true,
				plugins: [
					callouts(),
					elements(),
					steps(),
					tabs(),
					emoji(),
					code_blocks(),
					diagram(),
					embeds(),
					figures(),
					anchors(),
					toc(),
					external_links(),
					references(),
					citations(),
					numbering(),
					page_data(),
					link_check()
				]
			}),
			tailwindcss(),
			enhancedImages(),
			sveltekit({
				compilerOptions: {
					// Force runes mode for the project, except for libraries. Can be removed in svelte 6.
					runes: ({ filename }) => filename.split(/[/\\]/).includes('node_modules') ? undefined : true,
					experimental: { async: true }
				},
				adapter,
				experimental: { remoteFunctions: true, forkPreloads: true }
			})
		],
		server: {
			host: '0.0.0.0',
			fs: {
				allow: ['.', '../..']
			}
		},
		preview: {
			host: '0.0.0.0'
		},
		devtools: { apply: 'serve', clientAuth: true }
	};
});
