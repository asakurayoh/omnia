import slugify from '@sindresorhus/slugify';

/** A preview of the slug the server keeps: lowercase ASCII words joined by hyphens, accents dropped. */
export function slug(text: string): string {
    return slugify(text, { decamelize: false });
}

/** The slug of each property by its key in a form, for the requests, which name properties by slug. */
export function slugsByKey(properties: { key: string; slug: string }[]): Map<string, string> {
    return new Map(properties.map(({ key, slug }) => [key, slug]));
}
