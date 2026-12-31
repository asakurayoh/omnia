import type { ReactNode } from 'react';

import { PlainLayout } from '@/layouts/plain-layout';

interface Props {
    title: string;
    description?: string;
    children: ReactNode;
}

/** A page for a single form, before the person is signed in. */
export function FormLayout({ title, description, children }: Props) {
    return (
        <PlainLayout>
            <div className="flex w-full max-w-sm flex-col gap-5 text-left">
                <div className="flex flex-col gap-1.5">
                    <h1 className="text-2xl font-semibold">{title}</h1>
                    {description && <p className="text-muted-foreground">{description}</p>}
                </div>
                {children}
            </div>
        </PlainLayout>
    );
}
