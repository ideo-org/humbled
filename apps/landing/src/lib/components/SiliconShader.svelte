<script lang="ts">
	let canvasEl: HTMLCanvasElement | undefined = $state();

	const VERTEX_SHADER = `attribute vec2 a_position;
varying vec2 v_texCoord;
void main() {
  v_texCoord = a_position * 0.5 + 0.5;
  gl_Position = vec4(a_position, 0.0, 1.0);
}`;

	// Based directly on Stitch ANIMATION_6 shader (shader/code.html) with anti-aliased hairlines
	const FRAGMENT_SHADER = `precision highp float;
uniform float u_time;
uniform vec2 u_resolution;
uniform vec2 u_mouse;
varying vec2 v_texCoord;

float hash(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}

void main() {
    vec2 uv = (gl_FragCoord.xy - 0.5 * u_resolution.xy) / min(u_resolution.x, u_resolution.y);

    // Subtle mouse parallax
    vec2 m = (u_mouse / max(u_resolution, vec2(1.0))) - 0.5;
    uv += m * 0.05;

    float t = u_time * 0.35;

    // Silicon die grid coordinate systems (18x macro grid)
    vec2 grid1 = fract(uv * 18.0) - 0.5;
    vec2 id1 = floor(uv * 18.0);

    // Anti-aliased circuit bus hairlines
    float traceH = smoothstep(0.465, 0.495, abs(grid1.y)) * step(abs(grid1.x), 0.5);
    float traceV = smoothstep(0.465, 0.495, abs(grid1.x)) * step(abs(grid1.y), 0.5);
    float traces = max(traceH, traceV);

    // Cryptographic data pulse packets moving along silicon buses
    float pulseSpeed = 1.2;
    float pulse1 = sin(id1.x * 2.1 + id1.y * 3.7 + t * pulseSpeed * 3.0);
    float packet = smoothstep(0.82, 0.99, pulse1) * traces;

    // Glowing core secure enclave area (subtle radial energy)
    float dist = length(uv);
    float coreGlow = exp(-dist * 2.5) * 0.34;

    // Secondary sub-grid representing gate arrays & OTP fuses (54x micro grid)
    vec2 grid2 = fract(uv * 54.0) - 0.5;
    vec2 id2 = floor(uv * 54.0);
    float nodeDot = smoothstep(0.22, 0.05, length(grid2));
    float nodeActive = step(0.80, hash(id2 + floor(t * 0.6))) * nodeDot * 0.55;

    // Electric cryptographic green palette: #22E58B
    vec3 emerald = vec3(0.133, 0.898, 0.545);
    vec3 obsidianBg = vec3(0.038, 0.048, 0.043);
    vec3 darkGrid = vec3(0.075, 0.145, 0.108);
    vec3 cyanish = vec3(0.08, 0.72, 0.65);

    // Vignette
    float vig = smoothstep(1.35, 0.2, length(uv));

    // Combine layers
    vec3 color = obsidianBg;
    color += darkGrid * traces * 1.15;
    color += emerald * packet * 1.6;
    color += mix(emerald, cyanish, sin(t + uv.x * 4.0) * 0.5 + 0.5) * coreGlow;
    color += emerald * nodeActive;

    // Micro scanline effect
    float scanline = sin(gl_FragCoord.y * 1.5 - t * 4.0) * 0.02;
    color += scanline * emerald * 0.3;

    color *= vig;

    gl_FragColor = vec4(color, 1.0);
}`;

	$effect(() => {
		const canvas = canvasEl;
		if (!canvas) return;

		function syncSize() {
			if (!canvas) return;
			const dpr = Math.min(window.devicePixelRatio || 1, 2);
			const w = Math.round((canvas.clientWidth || 1280) * dpr);
			const h = Math.round((canvas.clientHeight || 720) * dpr);
			if (canvas.width !== w || canvas.height !== h) {
				canvas.width = w;
				canvas.height = h;
			}
		}

		let resizeObserver: ResizeObserver | undefined;
		if (typeof ResizeObserver !== 'undefined') {
			resizeObserver = new ResizeObserver(syncSize);
			resizeObserver.observe(canvas);
		}
		syncSize();

		const gl =
			canvas.getContext('webgl') ||
			(canvas.getContext('experimental-webgl') as WebGLRenderingContext | null);
		if (!gl) {
			return () => {
				resizeObserver?.disconnect();
			};
		}

		function compileShader(type: number, source: string) {
			if (!gl) return null;
			const shader = gl.createShader(type);
			if (!shader) return null;
			gl.shaderSource(shader, source);
			gl.compileShader(shader);
			return shader;
		}

		const vert = compileShader(gl.VERTEX_SHADER, VERTEX_SHADER);
		const frag = compileShader(gl.FRAGMENT_SHADER, FRAGMENT_SHADER);
		const program = gl.createProgram();
		if (!program || !vert || !frag) {
			return () => {
				resizeObserver?.disconnect();
			};
		}

		gl.attachShader(program, vert);
		gl.attachShader(program, frag);
		gl.linkProgram(program);
		gl.useProgram(program);

		const buffer = gl.createBuffer();
		gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
		gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);

		const posLoc = gl.getAttribLocation(program, 'a_position');
		gl.enableVertexAttribArray(posLoc);
		gl.vertexAttribPointer(posLoc, 2, gl.FLOAT, false, 0, 0);

		const uTime = gl.getUniformLocation(program, 'u_time');
		const uRes = gl.getUniformLocation(program, 'u_resolution');
		const uMouse = gl.getUniformLocation(program, 'u_mouse');

		const mouse = { x: canvas.width / 2, y: canvas.height / 2 };
		function handleMouseMove(event: MouseEvent) {
			if (!canvas) return;
			const rect = canvas.getBoundingClientRect();
			if (rect.width && rect.height) {
				const nx = (event.clientX - rect.left) / rect.width;
				const ny = 1.0 - (event.clientY - rect.top) / rect.height;
				mouse.x = nx * canvas.width;
				mouse.y = ny * canvas.height;
			}
		}

		window.addEventListener('mousemove', handleMouseMove, { passive: true });

		let rafId = 0;

		function renderFrame(timestamp: number) {
			if (!gl || !canvas) return;
			if (!resizeObserver) syncSize();
			gl.viewport(0, 0, canvas.width, canvas.height);
			if (uTime) gl.uniform1f(uTime, timestamp * 0.001);
			if (uRes) gl.uniform2f(uRes, canvas.width, canvas.height);
			if (uMouse) gl.uniform2f(uMouse, mouse.x, mouse.y);
			gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
			rafId = requestAnimationFrame(renderFrame);
		}

		rafId = requestAnimationFrame(renderFrame);

		return () => {
			cancelAnimationFrame(rafId);
			window.removeEventListener('mousemove', handleMouseMove);
			resizeObserver?.disconnect();
			gl.deleteBuffer(buffer);
			gl.deleteShader(vert);
			gl.deleteShader(frag);
			gl.deleteProgram(program);
		};
	});
</script>

<div class="absolute inset-0 w-full h-full pointer-events-none opacity-85 z-0">
	<canvas bind:this={canvasEl} class="block w-full h-full" aria-hidden="true"></canvas>
</div>
