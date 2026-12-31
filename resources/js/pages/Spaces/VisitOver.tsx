import { Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { useAddresses } from '@/hooks/use-addresses';
import { useTranslate } from '@/i18n';
import { PlainLayout } from '@/layouts/plain-layout';

/** The answer to the first request of a superadmin after the hour of their visit. */
export default function VisitOver({ space }: { space: string }) {
    const t = useTranslate();
    const { adminSpaces } = useAddresses();

    return (
        <PlainLayout>
            <div className="flex max-w-md flex-col gap-1.5">
                <h1 className="text-2xl font-semibold">{t('Your visit is over')}</h1>
                <p className="text-muted-foreground">
                    {t(
                        'A visit lasts one hour. If you were saving something in “:space”, it was not saved. To continue, enter the space again from the administration.',
                        { space },
                    )}
                </p>
            </div>
            <Button asChild>
                <Link href={adminSpaces}>{t('Go to the administration')}</Link>
            </Button>
        </PlainLayout>
    );
}
