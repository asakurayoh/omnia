import { describe, expect, it } from 'vite-plus/test';

import { diffEntities, diffText, type Part } from '@/components/activity-log/diff';

/** The parts as one text: `[-removed-]` and `{+added+}`. */
const marked = (parts: Part[]) =>
    parts
        .map(({ type, text }) => (type === 'same' ? text : type === 'removed' ? `[-${text}-]` : `{+${text}+}`))
        .join('');

describe('diffText', () => {
    it.each([
        [
            'A young heir lands on a planet of sand, and discovers the spice.',
            'A young heir lands on Arrakis, a world of sand, and discovers the spice.',
            'A young heir lands on [-a planet-] {+Arrakis, a world+} of sand, and discovers the spice.',
        ],
        ['Dune', 'Dune Messiah', 'Dune {+Messiah+}'],
        ['The great desert planet', 'The desert planet', 'The [-great-] desert planet'],
        ['A planet of sand.', 'A planet of sand!', 'A planet of sand[-.-] {+!+}'],
        ['Élan d’été', 'Élan d’hiver', 'Élan [-d’été-] {+d’hiver+}'],
        ['One line', 'One line\n\nAnd another', 'One line\n\n{+And another+}'],
    ])('marks only the words that changed: %j → %j', (before, after, expected) => {
        expect(marked(diffText(before, after))).toBe(expected);
    });

    it.each([
        ['To read again', 'A gift from Camille'],
        ['English', 'Français'],
        ['The spice of Arrakis', 'A novel of the far future'],
        // Only the spaces changed: nothing else could be marked.
        ['Dune  Messiah', 'Dune Messiah'],
    ])('shows both texts whole when almost all of it was rewritten: %j → %j', (before, after) => {
        expect(marked(diffText(before, after))).toBe(`[-${before}-]{+${after}+}`);
    });

    it('does not compare the words of texts that are too long', () => {
        const words = (word: string) => Array.from({ length: 2000 }, (_, index) => `${word}${index} shared`).join(' ');
        const [before, after] = [`Start ${words('old')}`, `Start ${words('new')}`];

        expect(diffText(before, after).filter(({ type }) => type !== 'same')).toHaveLength(2);
    });
});

describe('diffEntities', () => {
    const named = (...texts: string[]) => texts.map((text) => ({ id: text.split(' ')[0], text }));

    it.each([
        [['Frank'], ['Frank', 'Brian'], 'Frank, {+Brian+}'],
        [['Frank', 'Brian', 'Kevin'], ['Frank', 'Kevin'], 'Frank, [-Brian-], Kevin'],
        [['Brian', 'Frank'], ['Frank'], '[-Brian-], Frank'],
        [['Keanu (Neo)', 'Carrie'], ['Keanu (John)', 'Carrie'], '[-Keanu (Neo)-] {+Keanu (John)+}, Carrie'],
        [['Terry', 'Neil'], ['Neil', 'Terry'], 'Neil, Terry'],
        // Nothing in common: the old list, then the new one.
        [['Frank', 'Brian'], ['Terry'], '[-Frank, Brian-]{+Terry+}'],
        [[], ['Frank', 'Brian'], '{+Frank, Brian+}'],
        [['Frank'], [], '[-Frank-]'],
    ])('marks only the entities that changed: %j → %j', (before, after, expected) => {
        expect(marked(diffEntities(named(...before), named(...after)))).toBe(expected);
    });
});
