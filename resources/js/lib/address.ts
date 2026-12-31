const LONGEST = 40;

/** A valid address made from a name: lowercase letters without accents, digits and hyphens. */
export function suggestAddress(name: string): string {
    return simplify(name)
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-/, '')
        .slice(0, LONGEST)
        .replace(/-$/, '');
}

/** A text in lowercase letters without accents, to make an address or to search. */
export function simplify(text: string): string {
    return text
        .toLowerCase()
        .replaceAll('œ', 'oe')
        .replaceAll('æ', 'ae')
        .normalize('NFD')
        .replace(/\p{Mark}/gu, '');
}
