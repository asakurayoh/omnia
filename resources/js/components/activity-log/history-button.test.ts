import { describe, expect, it } from 'vite-plus/test';

import { historyTitle } from '@/components/activity-log/history-button';
import { translator } from '@/lib/i18n';

describe('historyTitle', () => {
    it('elides before a vowel in French', () => {
        expect(historyTitle('Dune', translator('fr'))).toBe('Historique de Dune');
        expect(historyTitle('Isaac Asimov', translator('fr'))).toBe('Historique d’Isaac Asimov');
        expect(historyTitle('Isaac Asimov', translator('en'))).toBe('History of Isaac Asimov');
    });
});
