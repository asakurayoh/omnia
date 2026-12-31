import { expect, test } from 'vite-plus/test';
import { suggestAddress } from '../lib/space-address';

test.each([
    ['Famille Côté-Roy', 'famille-cote-roy'],
    ["  L'Œuvre d'Ann! ", 'l-oeuvre-d-ann'],
    ['Club nº 7', 'club-n-7'],
    ['日本', ''],
    [`${'a'.repeat(39)} b`, 'a'.repeat(39)],
])('the address suggested for "%s" is "%s"', (name, address) => {
    expect(suggestAddress(name)).toBe(address);
});
