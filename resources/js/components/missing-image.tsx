import { ImageIcon } from 'lucide-react';

import { cn } from '@/lib/utils';

/** The place of an image that is missing: a grey 5:7 rectangle, like most covers, as wide as what holds it. */
export function MissingImage({ iconClassName }: { iconClassName?: string }) {
    return (
        <div className="bg-muted text-muted-foreground flex aspect-5/7 items-center justify-center rounded-md">
            <ImageIcon aria-hidden className={cn('size-6 opacity-60', iconClassName)} />
        </div>
    );
}
