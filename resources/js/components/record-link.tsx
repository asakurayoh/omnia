import { Link, usePage } from '@inertiajs/react';
import type { ComponentProps } from 'react';

import { rememberList } from '@/lib/way-back';

/** A link to the page of an item or an entity, which keeps the address it's opened from, for the way back. */
export function RecordLink({ href, onClick, ...props }: Omit<ComponentProps<typeof Link>, 'href'> & { href: string }) {
    const { url } = usePage();

    return (
        <Link
            href={href}
            {...props}
            onClick={(event) => {
                rememberList(href, url);
                onClick?.(event);
            }}
        />
    );
}
