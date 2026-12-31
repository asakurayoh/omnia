import type { ReactNode } from 'react';

import { Wordmark } from '@/components/wordmark';

/** A page without the menu, for people who aren't in a space. */
export function PlainLayout({ children }: { children: ReactNode }) {
    return (
        <main className="flex min-h-svh flex-col items-center justify-center gap-6 px-4 py-8 text-center wrap-anywhere">
            <Wordmark />
            {children}
        </main>
    );
}
