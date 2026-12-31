const LONGEST = 40;

/** A valid address made from the name of a space: lowercase letters without accents, digits and hyphens. */
export function suggestAddress(name: string): string {
    return name
        .toLowerCase()
        .replaceAll('œ', 'oe')
        .replaceAll('æ', 'ae')
        .normalize('NFD')
        .replace(/\p{Mark}/gu, '')
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-/, '')
        .slice(0, LONGEST)
        .replace(/-$/, '');
}
