import slugify from '@sindresorhus/slugify';

/** A preview of the slug the server keeps: lowercase ASCII words joined by hyphens, accents dropped. */
export function slug(text: string): string {
    return slugify(text, { decamelize: false });
}
