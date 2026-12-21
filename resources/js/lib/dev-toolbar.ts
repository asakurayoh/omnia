/** The session's choice to hide or show the dev toolbar's button. */
export type DevToolbarChoice = 'hidden' | 'shown';

/** What `?dev_toolbar=` asks the server to remember. */
export type DevToolbarAction = 'hide' | 'show';

/**
 * Whether the dev toolbar's button shows. Without a choice, a browser driven by automation (`navigator.webdriver`),
 * like Playwright taking screenshots, hides it.
 */
export function devToolbarVisible(choice: DevToolbarChoice | null, automated: boolean): boolean {
    return choice === null ? !automated : choice === 'shown';
}

/** The page at `url` with `?dev_toolbar=hide` or `show`, which the server keeps in the session. */
export function withDevToolbarChoice(url: string, action: DevToolbarAction): string {
    const parsed = new URL(url, 'http://localhost');
    parsed.searchParams.set('dev_toolbar', action);

    return `${parsed.pathname}${parsed.search}${parsed.hash}`;
}

/** The keys that hide or show the button: `⌥⇧D` on Apple devices, `Alt+Shift+D` elsewhere. */
export function devToolbarShortcut(userAgent: string): string {
    return /Mac|iPhone|iPad/.test(userAgent) ? '⌥⇧D' : 'Alt+Shift+D';
}

/** Whether a key press is the shortcut, by the key's position, since `⌥⇧D` types `Î` on a Mac. */
export function isDevToolbarShortcut(
    event: Pick<KeyboardEvent, 'altKey' | 'shiftKey' | 'ctrlKey' | 'metaKey' | 'code'>,
) {
    return event.altKey && event.shiftKey && !event.ctrlKey && !event.metaKey && event.code === 'KeyD';
}
