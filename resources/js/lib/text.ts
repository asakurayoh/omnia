import type { Locale } from '@/lib/i18n';
import type { Gender } from '@/types';

/** A name lowered to sit inside a sentence, except an acronym like "DVD". */
export function lowercaseName(name: string): string {
    return /^.\p{Lu}/u.test(name) ? name : name.charAt(0).toLowerCase() + name.slice(1);
}

export function capitalize(text: string): string {
    return text.charAt(0).toUpperCase() + text.slice(1);
}

// French takes an h as mute, the most common case (« Nouvel harmonica »); English, only in these words.
const silentEnglishH = /^(?:heir|honest|honou?r|hour)/;

/**
 * Whether a name starts with a vowel sound, which changes the word before it: “an album”, « Nouvel album ». The first
 * letter decides, accents aside.
 */
export function startsWithVowel(name: string, locale: Locale): boolean {
    const word = name.trim().toLowerCase().normalize('NFD');
    if (/^[aeiouæœ]/.test(word)) return true;

    return word.startsWith('h') && (locale === 'fr' || silentEnglishH.test(word));
}

/** The form of a type's name that a sentence agrees with, and the suffix of its keys: « Nouvel album » is `masculine_vowel`. */
type NameForm = Gender | `${Gender}_vowel`;

export function nameForm(name: string, gender: Gender, locale: Locale): NameForm {
    return startsWithVowel(name, locale) ? `${gender}_vowel` : gender;
}
