import { http, router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import { toast } from 'sonner';

import { useTranslate } from '@/i18n';

/**
 * The order of a list, which shows and saves each change at once.
 *
 * `saved` has the IDs in the order of the server, and `prop` is the name of the list in the page and in the request.
 * The requests aren't visits of Inertia: opening another page neither cancels them nor waits for their answer. They
 * leave one at a time, each with the whole order, so only the last counts.
 */
export function useSavedOrder(saved: readonly string[], action: string, prop: string) {
    const t = useTranslate();
    const [changed, setChanged] = useState<readonly string[] | null>(null);
    const waiting = useRef<readonly string[] | null>(null);
    const isSaving = useRef(false);
    const isShown = useRef(false);

    useEffect(() => {
        isShown.current = true;

        return () => {
            isShown.current = false;
        };
    }, []);

    const send = async (order: readonly string[]) => {
        try {
            await http.getClient().request({
                method: 'put',
                url: action,
                data: { [prop]: order },
                headers: { Accept: 'application/json' },
            });

            return true;
        } catch {
            return false;
        }
    };

    const save = async () => {
        let isSaved = true;
        isSaving.current = true;
        while (waiting.current) {
            const order = waiting.current;
            waiting.current = null;
            isSaved = await send(order);
        }
        isSaving.current = false;

        if (!isSaved) {
            toast(t('The order was not saved. Try again.'));
            setChanged(null);
        }
        // Someone else may have changed the list too.
        if (isShown.current) {
            router.reload({ only: [prop], onSuccess: () => !isSaving.current && setChanged(null) });
        }
    };

    const change = (order: readonly string[]) => {
        setChanged(order);
        waiting.current = order;
        if (!isSaving.current) void save();
    };

    // The server may send a list with other rows meanwhile: like it, put those that the order doesn't know last.
    const rank = (id: string) => {
        const index = changed?.indexOf(id) ?? 0;
        return index < 0 ? saved.length : index;
    };

    return [changed ? saved.toSorted((a, b) => rank(a) - rank(b)) : saved, change] as const;
}
