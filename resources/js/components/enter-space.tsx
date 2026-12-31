import { Form } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { useTranslate } from '@/i18n';

/** Opens a space from the administration. A superadmin who isn't a member visits it. */
export function EnterSpace({ name, visit }: { name: string; visit: string }) {
    const t = useTranslate();

    return (
        <Form action={visit} method="post">
            {({ processing }) => (
                <Button
                    type="submit"
                    variant="outline"
                    className="whitespace-nowrap"
                    disabled={processing}
                    aria-label={t('Enter “:name”', { name })}
                >
                    {t('Enter')}
                </Button>
            )}
        </Form>
    );
}
