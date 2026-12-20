import pluralize from 'pluralize';

import type { Locale } from '@/lib/i18n';
import { capitalize } from '@/lib/text';

const frenchExceptions: Record<string, string> = { ail: 'aulx', oeil: 'yeux', œil: 'yeux', ciel: 'cieux' };
const auEuWithS = ['bleu', 'émeu', 'landau', 'pneu', 'sarrau', 'lieu'];
const ouWithX = ['bijou', 'caillou', 'chou', 'genou', 'hibou', 'joujou', 'pou'];
const ailToAux = ['bail', 'corail', 'émail', 'soupirail', 'travail', 'vantail', 'vitrail'];
const alWithS = ['bal', 'cal', 'carnaval', 'cérémonial', 'chacal', 'festival', 'pal', 'récital', 'régal', 'val'];
// In "note de frais" or "bon de commande", only the words before the preposition take the plural.
const frenchPrepositions = ['de', 'du', 'des', 'à', 'au', 'aux', 'en', 'pour', 'sans', 'sur', 'avec'];

/** Changes only the ending, so "Compte AWS" keeps its capitals. */
function frenchWord(word: string): string {
    const lower = word.toLowerCase();
    const plural = frenchExceptions[lower] ?? frenchRule(lower);
    let kept = 0;

    while (kept < lower.length && lower[kept] === plural[kept]) kept++;

    const ending =
        word.length > 1 && word === word.toUpperCase() ? plural.slice(kept).toUpperCase() : plural.slice(kept);
    const result = word.slice(0, kept) + ending;

    return kept === 0 && word[0] !== lower[0] ? capitalize(result) : result;
}

function frenchRule(word: string): string {
    if (/[sxz]$/.test(word)) return word;
    if (/(au|eu)$/.test(word)) return auEuWithS.includes(word) ? `${word}s` : `${word}x`;
    if (word.endsWith('ou')) return ouWithX.includes(word) ? `${word}x` : `${word}s`;
    if (word.endsWith('ail')) return ailToAux.includes(word) ? `${word.slice(0, -3)}aux` : `${word}s`;
    if (word.endsWith('al')) return alWithS.includes(word) ? `${word}s` : `${word.slice(0, -2)}aux`;

    return `${word}s`;
}

function french(name: string): string {
    const words = name.split(' ');
    const end = words.findIndex(
        (word, index) => index > 0 && (frenchPrepositions.includes(word.toLowerCase()) || /^d['’]/i.test(word)),
    );

    return words.map((word, index) => (end === -1 || index < end ? frenchWord(word) : word)).join(' ');
}

function english(name: string): string {
    return pluralize.plural(name);
}

/**
 * The plurals of a name, most likely first. The name may be French or English whatever the application's language, so
 * both rules apply; when they disagree, the application's language comes first.
 */
export function pluralSuggestions(singular: string, locale: Locale): string[] {
    const name = singular.trim().replace(/\s+/g, ' ');

    if (!name) return [];

    const ordered = locale === 'fr' ? [french(name), english(name)] : [english(name), french(name)];

    return [...new Set(ordered)];
}
