import { router } from '@inertiajs/react';
import { useEffect } from 'react';

/** Calls back when the address changes, with the Back button too. */
export function useNavigation(onNavigate: () => void) {
    useEffect(() => router.on('navigate', onNavigate));
}
