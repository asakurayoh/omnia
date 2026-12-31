import type { ReactNode } from 'react';

import { Wordmark } from '@/components/wordmark';

/** A page without the menu: only the logo above its content. */
export function PlainLayout({ children }: { children: ReactNode }) {
    return (
        <main
            tabIndex={-1}
            className="flex min-h-svh flex-col items-center justify-center gap-6 px-4 py-8 text-center wrap-anywhere outline-none"
        >
            <Wordmark />
            {children}
        </main>
    );
}
