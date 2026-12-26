import type { InertiaLinkProps } from '@inertiajs/react';

export function toUrl(url: NonNullable<InertiaLinkProps['href']>): string {
    return typeof url === 'string' ? url : url.url;
}

/**
 * The body of the page, where a dialog opened from another one renders so that its form stays out of the other's.
 * Undefined while rendering on the server.
 */
export function bodyContainer(): HTMLElement | undefined {
    return typeof document === 'undefined' ? undefined : document.body;
}

/** The backdrop of an alert dialog over a form: light and without blur, so the form stays readable. */
export const lightBackdrop = 'bg-black/30 backdrop-blur-none';

/** The ids of what describes a control, for its `aria-describedby`. */
export function describedByAll(...ids: (string | false | null | undefined)[]): string | undefined {
    return ids.filter(Boolean).join(' ') || undefined;
}

export { cn } from 'cn';
