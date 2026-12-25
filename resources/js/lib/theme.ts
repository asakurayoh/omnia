import { router } from '@inertiajs/react';
import { type LucideIcon, MonitorIcon, MoonIcon, SunIcon } from 'lucide-react';

import type { TranslationKey } from '@/lib/i18n';
import type { SharedProps } from '@/types';

/** `system` follows the device's light or dark preference. */
export type Theme = 'system' | 'light' | 'dark';

export const themes: { theme: Theme; icon: LucideIcon; label: TranslationKey }[] = [
    { theme: 'system', icon: MonitorIcon, label: 'theme.system' },
    { theme: 'light', icon: SunIcon, label: 'theme.light' },
    { theme: 'dark', icon: MoonIcon, label: 'theme.dark' },
];

/**
 * Where the dev toolbar forces a theme in this browser, for signed-out pages only. The user's own theme is never
 * written there: signed out, Omnia follows the device.
 */
const STORED_THEME_KEY = 'omnia.theme';

function asTheme(value: string | null | undefined): Theme {
    return value === 'light' || value === 'dark' ? value : 'system';
}

/**
 * Whether the page shows light or dark: the signed-in user's theme, else the one stored in this browser, else the
 * device's. The script in `resources/views/app.html` makes the same choice before the first paint.
 */
export function shownTheme(userTheme: Theme | null, storedTheme: string | null, deviceDark: boolean): 'light' | 'dark' {
    const theme = userTheme ?? asTheme(storedTheme);

    if (theme === 'system') {
        return deviceDark ? 'dark' : 'light';
    }

    return theme;
}

/** The theme the dev toolbar forced in this browser, or `system`. */
export function storedTheme(): Theme {
    return asTheme(typeof window === 'undefined' ? null : window.localStorage.getItem(STORED_THEME_KEY));
}

/** Force a theme in this browser, for signed-out pages; `system` forgets it. Only the dev toolbar does this. */
export function storeTheme(theme: Theme) {
    if (theme === 'system') {
        window.localStorage.removeItem(STORED_THEME_KEY);
    } else {
        window.localStorage.setItem(STORED_THEME_KEY, theme);
    }
}

/**
 * Show the signed-in user's theme, or, with `null`, the stored one or the device's. `data-theme` keeps the user's
 * theme for the root view's script, whose listener follows the device's changes.
 */
export function applyTheme(userTheme: Theme | null) {
    if (typeof document === 'undefined') {
        return;
    }

    const root = document.documentElement;
    if (userTheme === null) {
        delete root.dataset.theme;
    } else {
        root.dataset.theme = userTheme;
    }

    const deviceDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
    const shown = shownTheme(userTheme, window.localStorage.getItem(STORED_THEME_KEY), deviceDark);
    root.classList.toggle('dark', shown === 'dark');

    const bar = document.querySelector<HTMLMetaElement>('meta[name=theme-color]');
    if (bar) bar.content = bar.dataset[shown] ?? bar.content;
}

/**
 * Save the signed-in user's theme. The shared user takes it at once, so the page and every control showing it change
 * before the server answers, and take the old one back if it refuses. The dev toolbar has its own `address`, which
 * leaves the activity log alone.
 */
export function saveTheme(theme: Theme, address = '/profile/theme') {
    router.put(
        address,
        { theme },
        {
            preserveScroll: true,
            preserveState: true,
            optimistic: (props) => {
                const { auth } = props as unknown as SharedProps;

                return auth.user ? { auth: { user: { ...auth.user, theme } } } : {};
            },
        },
    );
}
