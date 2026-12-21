import { describe, expect, it } from 'vite-plus/test';

import { translator } from '@/lib/i18n';
import { capitalize, lowercaseName, nameForm, startsWithVowel } from '@/lib/text';

describe('lowercaseName', () => {
    it('lowers a name but keeps an acronym', () => {
        expect(lowercaseName('Book')).toBe('book');
        expect(lowercaseName('DVD')).toBe('DVD');
    });
});

describe('capitalize', () => {
    it('capitalizes the first letter only', () => {
        expect(capitalize('livre sans titre')).toBe('Livre sans titre');
    });
});

describe('startsWithVowel', () => {
    it('goes by the first letter, accents aside', () => {
        expect(startsWithVowel('Album', 'en')).toBe(true);
        expect(startsWithVowel('écusson', 'fr')).toBe(true);
        expect(startsWithVowel('Œuvre', 'fr')).toBe(true);
        expect(startsWithVowel('book', 'en')).toBe(false);
        expect(startsWithVowel('yo-yo', 'en')).toBe(false);
        expect(startsWithVowel('', 'en')).toBe(false);
        expect(startsWithVowel('45 tours', 'fr')).toBe(false);
    });

    it('takes an h as mute in French, and in English only in words like hour', () => {
        expect(startsWithVowel('harmonica', 'fr')).toBe(true);
        expect(startsWithVowel('harmonica', 'en')).toBe(false);
        expect(startsWithVowel('Hourglass', 'en')).toBe(true);
        expect(startsWithVowel('heirloom', 'en')).toBe(true);
    });
});

describe('nameForm', () => {
    const fr = translator('fr');
    const en = translator('en');
    const newItem = (name: string, gender: 'masculine' | 'feminine') =>
        fr(`items.new_${nameForm(name, gender, 'fr')}`, { name });
    const added = (name: string) => en(`activity.item_created_${nameForm(name, 'masculine', 'en')}`, { name });

    it('agrees the French adjective with the name', () => {
        expect(newItem('album', 'masculine')).toBe('Nouvel album');
        expect(newItem('harmonica', 'masculine')).toBe('Nouvel harmonica');
        expect(newItem('livre', 'masculine')).toBe('Nouveau livre');
        expect(newItem('figurine', 'feminine')).toBe('Nouvelle figurine');
        expect(newItem('affiche', 'feminine')).toBe('Nouvelle affiche');
    });

    it('agrees the English article with the name', () => {
        expect(added('book')).toBe('Added a book');
        expect(added('album')).toBe('Added an album');
        expect(en(`activity.item_updated_${nameForm('hourglass', 'feminine', 'en')}`, { name: 'hourglass' })).toBe(
            'Edited an hourglass',
        );
    });
});
