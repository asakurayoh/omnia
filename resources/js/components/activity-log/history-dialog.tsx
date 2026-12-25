import { type ReactNode, useEffect, useRef, useState } from 'react';

import { actionOf } from '@/components/activity-log/action';
import { mergedTitle } from '@/components/activity-log/activity-entry';
import { authorName } from '@/components/activity-log/author';
import { Days } from '@/components/activity-log/days';
import { Entry } from '@/components/activity-log/entry';
import { historyTitle } from '@/components/activity-log/history-button';
import { FormDialogBody, FormDialogContent } from '@/components/form-dialog';
import { Button } from '@/components/ui/button';
import { Dialog } from '@/components/ui/dialog';
import { Spinner } from '@/components/ui/spinner';
import { useRetained } from '@/hooks/use-retained';
import { fetchJson } from '@/lib/fetch-json';
import { useTranslation } from '@/lib/i18n';
import type { HistoryEntry } from '@/types';

/** The item or the entity whose history shows: its address, like `/items/01J…`, and its title. */
export type HistoryTarget = { path: string; name: string };

/** The changes of an item or an entity, newest first. It is open while there is a target. */
export function HistoryDialog({ target, onClose }: { target: HistoryTarget | null; onClose: () => void }) {
    const t = useTranslation();
    const shown = useRetained(target);

    return (
        <Dialog open={!!target} onOpenChange={(open) => !open && onClose()}>
            {shown && (
                <FormDialogContent title={historyTitle(shown.name, t)} description={t('history.description')}>
                    <FormDialogBody>
                        <Changes key={shown.path} path={shown.path} />
                    </FormDialogBody>
                </FormDialogContent>
            )}
        </Dialog>
    );
}

type Page = { entries: HistoryEntry[]; next: string | null };

function loadPage(path: string, cursor: string | null, signal: AbortSignal): Promise<Page> {
    const query = cursor ? `?${new URLSearchParams({ cursor })}` : '';

    return fetchJson(`${path}/history${query}`, signal);
}

/** Loads the newest changes at once, and the older ones a page at a time. */
function Changes({ path }: { path: string }) {
    const t = useTranslation();
    const [{ entries, next }, setLoaded] = useState<Page>({ entries: [], next: null });
    const [status, setStatus] = useState<'loading' | 'loaded' | 'failed'>('loading');
    const request = useRef<AbortController>(undefined);
    const list = useRef<HTMLDivElement>(null);

    const load = async (cursor: string | null) => {
        const controller = new AbortController();
        request.current?.abort();
        request.current = controller;
        setStatus('loading');
        try {
            const page = await loadPage(path, cursor, controller.signal);
            // The button that had the focus goes away with the last page.
            if (cursor && !page.next) list.current?.focus({ preventScroll: true });
            setLoaded((loaded) => ({ ...page, entries: [...loaded.entries, ...page.entries] }));
            setStatus('loaded');
        } catch {
            if (!controller.signal.aborted) setStatus('failed');
        }
    };

    useEffect(() => {
        void load(null);

        return () => request.current?.abort();
    }, []);

    const isEmpty = entries.length === 0;
    const more = () => {
        if (status === 'loading') return;
        // Nothing but the loading text shows then, without the button that has the focus.
        if (isEmpty) list.current?.focus({ preventScroll: true });
        void load(next);
    };

    return (
        <div ref={list} tabIndex={-1} className="flex flex-col gap-4 outline-none">
            {isEmpty && status !== 'failed' && (
                <p role="status" className="text-muted-foreground py-6 text-center text-sm">
                    {t(status === 'loading' ? 'history.loading' : 'history.empty')}
                </p>
            )}
            {!isEmpty && (
                <Days entries={entries}>{(entry) => <Entry entry={entry} heading={<Heading entry={entry} />} />}</Days>
            )}
            {status === 'failed' && (
                <p role="alert" className="text-destructive text-center text-sm">
                    {t('history.load_failed')}
                </p>
            )}
            {(next || status === 'failed') && (
                <Button
                    variant="outline"
                    // Not disabled while it loads, or it would lose the focus.
                    aria-disabled={status === 'loading'}
                    onClick={more}
                    className="self-center"
                >
                    {status === 'loading' && <Spinner />}
                    {t(status === 'failed' ? 'history.retry' : 'history.show_more')}
                </Button>
            )}
        </div>
    );
}

/** “**Edited** by Camille Roy”: the dialog's title already names what changed. */
function Heading({ entry }: { entry: HistoryEntry }): ReactNode {
    const t = useTranslation();
    const text =
        entry.event === 'merged'
            ? t('history.merged', { name: mergedTitle(entry, t) })
            : t(actionOf(entry.event) === 'added' ? 'history.added' : 'history.edited');
    const action = <strong className="font-semibold">{text}</strong>;
    if (!entry.author) return action;

    return (
        <span className="text-muted-foreground">
            {t.rich('history.by', {
                action: <span className="text-foreground">{action}</span>,
                author: authorName(entry.author, entry.author.name, t),
            })}
        </span>
    );
}
