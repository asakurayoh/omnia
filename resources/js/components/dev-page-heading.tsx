import { Link } from '@inertiajs/react';
import { ArrowLeftIcon } from 'lucide-react';

/** The title of a page of the dev toolbar, under a link back to the application, whose header it doesn't have. */
export function DevPageHeading({ title }: { title: string }) {
    return (
        <>
            <Link href="/" className="text-muted-foreground hover:text-foreground flex items-center gap-1 text-sm">
                <ArrowLeftIcon className="size-4" />
                Omnia
            </Link>
            <h1 className="text-xl font-semibold">{title}</h1>
        </>
    );
}
