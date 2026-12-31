import { expect, test } from 'vite-plus/test';
import { translate } from '../i18n';

test('a text exists in both languages', () => {
    expect(translate('fr', 'Hello :recipient,', { recipient: 'Ann' })).toBe('Bonjour Ann,');
    expect(translate('en', 'Hello :recipient,', { recipient: 'Ann' })).toBe('Hello Ann,');
});

test('a value is never read as a placeholder', () => {
    expect(translate('en', 'Hello :recipient,', { recipient: ':recipient' })).toBe('Hello :recipient,');
});

test('a placeholder without a value stays visible', () => {
    expect(translate('en', 'Hello :recipient,')).toBe('Hello :recipient,');
});
