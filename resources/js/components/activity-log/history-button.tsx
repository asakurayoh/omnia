import { HistoryIcon } from 'lucide-react';

import { Button } from '@/components/ui/button';
import { type Translate, useTranslation } from '@/lib/i18n';
import { startsWithVowel } from '@/lib/text';

/** “History of Dune”, « Historique d’Arrakis » in French. */
export function historyTitle(name: string, t: Translate): string {
    return t(startsWithVowel(name, t.locale) ? 'history.title_vowel' : 'history.title', { name });
}

/** The icon that opens the history of the item or the entity called `name`, beside the one that deletes it. */
export function HistoryButton({ name, onClick }: { name: string; onClick: () => void }) {
    const t = useTranslation();

    return (
        <Button
            variant="ghost"
            size="icon"
            aria-label={historyTitle(name, t)}
            onClick={onClick}
            className="text-muted-foreground size-8"
        >
            <HistoryIcon />
        </Button>
    );
}
