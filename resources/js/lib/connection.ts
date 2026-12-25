import { HttpNetworkError } from '@inertiajs/core';
import { toast } from '@ui-sdk/react/toast';

import type { Translate } from '@/lib/i18n';

/** Whether a request failed because the server couldn't be reached, rather than for an error in its answer. */
export function isConnectionLost(error: unknown): boolean {
    return error instanceof HttpNetworkError;
}

/** Says that a request couldn't reach the server. Its id keeps a single one on screen, however many requests fail. */
export function toastConnectionLost(t: Translate) {
    toast.error(t('errors.no_connection'), { id: 'no-connection' });
}
