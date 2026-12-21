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

export { cn } from 'cn';
