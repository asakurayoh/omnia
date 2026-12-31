import { usePage } from '@inertiajs/react';
import { useEffect } from 'react';
import { toast } from 'sonner';

/** Shows the message that the server sent with the page. */
export function useFlashToast() {
    const { flash } = usePage();

    // The flash data is new after each visit, so the same message can show twice in a row.
    useEffect(() => {
        if (typeof flash?.toast === 'string') toast(flash.toast);
    }, [flash]);
}
