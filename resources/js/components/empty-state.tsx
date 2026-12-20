import type { LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';

/** A list with nothing to show: an icon, a title, a description, and an action if any (see `docs/design.md`). */
export function EmptyState({
    icon: Icon,
    title,
    description,
    children,
}: {
    icon: LucideIcon;
    title: string;
    description: string;
    children?: ReactNode;
}) {
    return (
        <div className="flex flex-col items-center gap-4 rounded-2xl border border-dashed px-6 py-16 text-center">
            <span className="bg-muted text-muted-foreground flex size-14 items-center justify-center rounded-2xl">
                <Icon className="size-7" />
            </span>
            <div className="flex max-w-md flex-col gap-1.5">
                <h2 className="text-lg font-semibold">{title}</h2>
                <p className="text-muted-foreground text-sm">{description}</p>
            </div>
            {children}
        </div>
    );
}
