const STORY_SEEN_KEY = 'humbled_story_seen';
const LAST_ROUTE_KEY = 'humbled_last_route';
const SCREENSAVER_IDLE_KEY = 'humbled_screensaver_idle_minutes';
const DEFAULT_SCREENSAVER_IDLE_MINUTES = 5;

function readSavedScreensaverIdleMinutes(): number {
	if (typeof window === 'undefined') return DEFAULT_SCREENSAVER_IDLE_MINUTES;
	try {
		const raw = window.localStorage.getItem(SCREENSAVER_IDLE_KEY);
		if (raw === null) return DEFAULT_SCREENSAVER_IDLE_MINUTES;
		const parsed = Number(raw);
		if (!Number.isFinite(parsed) || parsed < 0) return DEFAULT_SCREENSAVER_IDLE_MINUTES;
		return Math.min(120, Math.round(parsed));
	} catch {
		return DEFAULT_SCREENSAVER_IDLE_MINUTES;
	}
}

const NON_RESUMABLE_PREFIXES = ['/oauth/device', '/auth/device', '/sign'];

function readSavedLastRoute(): string | null {
	if (typeof window === 'undefined') return null;
	try {
		const saved = window.localStorage.getItem(LAST_ROUTE_KEY);
		if (!saved || saved === '/' || NON_RESUMABLE_PREFIXES.some((p) => saved.startsWith(p))) {
			return null;
		}
		return saved;
	} catch {
		return null;
	}
}

class DesktopStore {
	minimized = $state(false);
	launchpadOpen = $state(false);
	guideOpen = $state(false);
	storyOpen = $state(false);
	storyMode = $state<'intro' | 'screensaver'>('intro');
	screensaverIdleMinutes = $state<number>(readSavedScreensaverIdleMinutes());
	appleMenuOpen = $state(false);
	osReady = $state(false);
	lastRoute = $state<string | null>(readSavedLastRoute());

	markOsReady() {
		this.osReady = true;
	}

	syncForRoute(pathname: string) {
		this.minimized = false;
		this.launchpadOpen = false;
		this.appleMenuOpen = false;
		if (
			typeof window !== 'undefined' &&
			pathname &&
			pathname !== '/' &&
			!NON_RESUMABLE_PREFIXES.some((p) => pathname.startsWith(p))
		) {
			this.lastRoute = pathname;
			try {
				window.localStorage.setItem(LAST_ROUTE_KEY, pathname);
			} catch {
				// Ignore storage access errors
			}
		}
	}

	openLaunchpad() {
		this.appleMenuOpen = false;
		this.launchpadOpen = true;
	}

	closeLaunchpad() {
		this.launchpadOpen = false;
	}

	toggleLaunchpad() {
		this.appleMenuOpen = false;
		this.launchpadOpen = !this.launchpadOpen;
	}

	minimize() {
		this.launchpadOpen = false;
		this.minimized = true;
	}

	restore() {
		this.minimized = false;
	}

	openGuide() {
		this.appleMenuOpen = false;
		this.launchpadOpen = false;
		this.guideOpen = true;
	}

	closeGuide() {
		this.guideOpen = false;
	}

	openStory() {
		this.appleMenuOpen = false;
		this.launchpadOpen = false;
		this.storyMode = 'intro';
		this.storyOpen = true;
	}

	openScreensaver() {
		this.appleMenuOpen = false;
		this.launchpadOpen = false;
		this.storyMode = 'screensaver';
		this.storyOpen = true;
	}

	setScreensaverIdleMinutes(minutes: number) {
		const normalized = Number.isFinite(minutes) ? Math.max(0, Math.min(120, Math.round(minutes))) : DEFAULT_SCREENSAVER_IDLE_MINUTES;
		this.screensaverIdleMinutes = normalized;
		if (typeof window !== 'undefined') {
			try {
				window.localStorage.setItem(SCREENSAVER_IDLE_KEY, String(normalized));
			} catch {
				// Ignore storage access errors
			}
		}
	}

	closeStory(markSeen = true) {
		this.storyOpen = false;
		if (markSeen && typeof window !== 'undefined') {
			try {
				window.localStorage.setItem(STORY_SEEN_KEY, '1');
			} catch {
				// Ignore storage access errors
			}
		}
	}

	shouldAutoLaunchStory(isReturningUser = false): boolean {
		if (typeof window === 'undefined' || typeof navigator === 'undefined') return false;
		if (navigator.webdriver || isReturningUser || Boolean(this.lastRoute)) return false;
		try {
			return window.localStorage.getItem(STORY_SEEN_KEY) !== '1';
		} catch {
			return false;
		}
	}

	toggleAppleMenu() {
		this.appleMenuOpen = !this.appleMenuOpen;
	}

	closeAppleMenu() {
		this.appleMenuOpen = false;
	}
}

export const desktopStore = new DesktopStore();
