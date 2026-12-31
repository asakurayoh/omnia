import { usePage } from '@inertiajs/react';

/** The addresses of the main site's pages, in its language: see `src/support/addresses.rs`. */
interface Addresses {
    signIn: string;
    signInCode: string;
    signOut: string;
    profile: string;
    profileEmail: string;
    confirmEmail: string;
    undoEmail: string;
    otherSessions: string;
    adminSpaces: string;
    adminNewSpace: string;
    adminInstallation: string;
}

export function useAddresses(): Addresses {
    return usePage<{ addresses: Addresses }>().props.addresses;
}
