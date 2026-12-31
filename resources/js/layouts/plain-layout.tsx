import type { ReactNode } from 'react';

import { VisitBanner } from '@/components/visit-banner';
import { Wordmark } from '@/components/wordmark';

/** A page without the menu: only the logo above its content, and the banner of a visit. */
export function PlainLayout({ children }: { children: ReactNode }) {
    return (
        <div className="flex min-h-svh flex-col">
            <div className="sticky top-0 z-40">
                <VisitBanner />
            </div>
            <main
                tabIndex={-1}
                className="flex grow flex-col items-center justify-center gap-6 px-4 py-8 text-center wrap-anywhere outline-none"
            >
                <Wordmark />
                {children}
            </main>
        </div>
    );
}
