import { useState } from 'react';

import { suggestAddress } from '@/lib/address';

/** The address of a form. A new one follows the name, until someone changes it. */
export function useSuggestedAddress(current?: string) {
    const isNew = current === undefined;
    const [address, setAddress] = useState(current ?? '');
    const [isSuggested, setIsSuggested] = useState(isNew);

    return {
        address,
        followName: (name: string) => isSuggested && setAddress(suggestAddress(name)),
        changeAddress: (value: string) => {
            setAddress(value);
            setIsSuggested(isNew && value === '');
        },
    };
}
