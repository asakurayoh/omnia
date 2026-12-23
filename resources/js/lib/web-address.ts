import type { WebAddress } from '@/types';

/**
 * The value of a property of the `url` kind: a web address, with an optional text to show in its place. The server has
 * the last word on an address, with the same rules, in `src/models/web_address.rs`; both run the cases of
 * `tests/fixtures/web-addresses.json`.
 */

/** The most characters of an address, as `ADDRESS_LENGTH` in `src/models/web_address.rs`. */
export const maxAddressLength = 2048;

export function isWebAddress(value: unknown): value is WebAddress {
    if (typeof value !== 'object' || value === null) return false;
    const { url, text } = value as Record<string, unknown>;

    return typeof url === 'string' && (text === undefined || typeof text === 'string');
}

/**
 * A stored address, when a link may open it: `http` or `https`, without a user name nor a password. Every `href` made
 * from a value comes from here, since a value that got in another way than the form could run a script.
 */
export function openableUrl(address: string): URL | null {
    if (!URL.canParse(address)) return null;

    const url = new URL(address);

    return ['http:', 'https:'].includes(url.protocol) && !url.username && !url.password ? url : null;
}

/** An address as it's typed: `https://` is added to one that starts with a domain. */
export function typedUrl(typed: string): URL | null {
    const address = typed.trim();
    // No scheme that a browser opens has a dot, but `example.com:8080` would be read as one.
    const startsWithDomain = address.split(/[/?#:]/, 1)[0].includes('.');

    return openableUrl(startsWithDomain ? `https://${address}` : address);
}

/** The domain, without `www.`. */
export function domainOf(url: URL): string {
    return url.hostname.replace(/^www\.(?=.*\.)/, '');
}

/** An address where nothing opens it, after its text: “The book’s page (https://example.com)”. */
export function addressText({ url, text }: WebAddress): string {
    return text ? `${text} (${url})` : url;
}
