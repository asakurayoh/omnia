import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { useTranslation } from '@/lib/i18n';

export type LoadingStatus = 'loading' | 'loaded' | 'failed';

/** Loads the next records of a list under the others, or tries again when they didn't load. */
export function ShowMoreButton({
    status,
    onClick,
    className,
    describedBy,
}: {
    status: LoadingStatus;
    onClick: () => void;
    className?: string;
    /** The id of what says which list it is, when the page has several. */
    describedBy?: string;
}) {
    const t = useTranslation();
    const isLoading = status === 'loading';

    return (
        <Button
            variant="outline"
            // Not disabled while it loads, or it would lose the focus.
            aria-disabled={isLoading}
            aria-describedby={describedBy}
            onClick={() => !isLoading && onClick()}
            className={className}
        >
            {isLoading && <Spinner />}
            {t(status === 'failed' ? 'common.retry' : 'common.show_more')}
        </Button>
    );
}
