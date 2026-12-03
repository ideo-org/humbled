const STORY_SEEN_KEY = 'humbled_story_seen';

class DesktopStore {
	minimized = $state(false);
	guideOpen = $state(false);
	storyOpen = $state(false);
	appleMenuOpen = $state(false);
	osReady = $state(false);

	markOsReady() {
		this.osReady = true;
	}

	syncForRoute(_pathname: string) {
		this.minimized = false;
		this.appleMenuOpen = false;
	}

	minimize() {
		this.minimized = true;
	}

	restore() {
		this.minimized = false;
	}

	openGuide() {
		this.appleMenuOpen = false;
		this.guideOpen = true;
	}

	closeGuide() {
		this.guideOpen = false;
	}

	openStory() {
		this.appleMenuOpen = false;
		this.storyOpen = true;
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

	shouldAutoLaunchStory(): boolean {
		if (typeof window === 'undefined' || typeof navigator === 'undefined') return false;
		if (navigator.webdriver) return false;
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
