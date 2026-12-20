import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { useMinimumDuration } from '@/hooks/use-minimum-duration';
import type { useShake } from '@/hooks/use-shake';
import { useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';

/**
 * The save button. While saving, and for at least 200 ms, a spinner replaces its label without changing its size.
 * A shake from `useShake` waits until the spinner is gone, so it isn't hidden under it. It stays disabled until a
 * field changes.
 */
export function SaveButton({
    processing,
    changed,
    shaking,
}: {
    processing: boolean;
    changed: boolean;
    shaking?: Omit<ReturnType<typeof useShake>, 'shake'>;
}) {
    const t = useTranslation();
    const saving = useMinimumDuration(processing, 200);

    return (
        <Button
            type="submit"
            disabled={saving || !changed}
            className={cn('relative', !saving && shaking?.className)}
            onAnimationEnd={shaking?.onAnimationEnd}
        >
            <span className={cn(saving && 'invisible')}>{t('common.save')}</span>
            {saving && (
                <span className="absolute inset-0 flex items-center justify-center">
                    <Spinner />
                </span>
            )}
        </Button>
    );
}
