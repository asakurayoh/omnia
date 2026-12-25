import { describe, expect, it } from 'vite-plus/test';

import { translator } from '@/lib/i18n';
import { normalizeText, ruleError, rulesDraftOf, rulesErrors, rulesOf, showText } from '@/lib/property-rules';
import { shippedIsbnRanges } from '@/lib/shipped-isbn-ranges';
import type { TextFormat } from '@/types';

import formatCases from '../../../tests/fixtures/text-formats.json';

// `tests/property_rules.rs` runs the same cases against `TextFormat`.
describe('the formats the server has too', () => {
    type Case = { format: TextFormat; text: string; stored: string | null; shown: string };

    it.each(formatCases as Case[])('$format $text', ({ format, text, stored, shown }) => {
        expect(normalizeText(format, text)).toBe(stored);
        expect(showText(format, text, shippedIsbnRanges)).toBe(shown);
    });
});

describe('ruleError', () => {
    const t = translator('en');

    it('gives the limits of a number', () => {
        expect(ruleError({ min: 1450, max: 2100 }, 1450)).toBeUndefined();
        expect(t.message(ruleError({ min: 1450, max: 2100 }, 19650))).toBe('Enter a number between 1450 and 2100.');
        expect(t.message(ruleError({ min: 0 }, -1))).toBe('Enter a number of at least 0.');
        expect(t.message(ruleError({ max: -5 }, 0))).toBe('Enter a number of at most -5.');
    });

    it('counts the characters of a text as the server does, without the spaces around', () => {
        expect(ruleError({ max_length: 2 }, ' 😀😀 ')).toBeUndefined();
        expect(t.message(ruleError({ max_length: 1 }, 'ab'))).toBe('Enter at most 1 character.');
        expect(t.message(ruleError({ min_length: 3 }, 'ab'))).toBe('Enter at least 3 characters.');
    });
});

describe('the rules of the property dialog', () => {
    const draft = {
        ...rulesDraftOf(null),
        format: 'isbn' as const,
        min_length: '2',
        max_length: '300',
        min: '5',
        max: '4',
    };
    const readable = () => false;

    it('keeps those of the kind only', () => {
        expect(rulesOf('text', draft)).toEqual({ format: 'isbn' });
        expect(rulesOf('text', { ...draft, format: null })).toEqual({ min_length: 2, max_length: 300 });
        expect(rulesOf('number', draft)).toEqual({ min: 5, max: 4 });
        expect(rulesOf('boolean', draft)).toBeNull();
        expect(rulesOf('number', rulesDraftOf(null))).toBeNull();
        expect(rulesOf('date', { ...draft, precision: 'month' })).toEqual({ precision: 'month' });
        expect(rulesOf('number', { ...rulesDraftOf(null), precision: 'month' })).toBeNull();
    });

    it('refuses limits that make no sense, as the server does', () => {
        expect(rulesErrors('number', draft, readable)).toEqual({ min: 'errors.min_above_max' });
        expect(rulesErrors('text', { ...draft, format: null }, readable)).toEqual({
            max_length: 'errors.between?min=1&max=255',
        });
        expect(rulesErrors('long_text', { ...draft, min_length: '0' }, readable)).toEqual({
            min_length: 'errors.at_least?min=1',
        });
        expect(rulesErrors('number', { ...draft, min: '1.5' }, readable)).toEqual({ min: 'errors.whole_number' });
        expect(rulesErrors('number', { ...draft, min: '' }, (name) => name === 'min')).toEqual({
            min: 'errors.whole_number',
        });
        expect(rulesErrors('text', draft, readable)).toEqual({});
    });
});

describe('the maximum of a gallery', () => {
    const errors = (max_images: string) => rulesErrors('gallery', { ...rulesDraftOf(null), max_images }, () => false);

    it('is 10 until another one is typed', () => {
        expect(rulesOf('gallery', rulesDraftOf(null))).toEqual({ max_images: 10 });
        expect(rulesOf('gallery', { ...rulesDraftOf(null), max_images: '' })).toEqual({ max_images: 10 });
        expect(rulesOf('gallery', { ...rulesDraftOf(null), max_images: '5' })).toEqual({ max_images: 5 });
        expect(rulesOf('text', rulesDraftOf(null))).toBeNull();
    });

    it('is a whole number from 1 to 50', () => {
        expect([errors('1'), errors('50')]).toEqual([{}, {}]);
        for (const most of ['0', '51']) expect(errors(most)).toEqual({ max_images: 'errors.between?min=1&max=50' });
        expect(errors('2.5')).toEqual({ max_images: 'errors.whole_number' });
    });
});
