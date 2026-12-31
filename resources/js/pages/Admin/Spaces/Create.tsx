import { Form, Link } from '@inertiajs/react';
import type { ReactElement } from 'react';

import { PageHeader } from '@/components/page-header';
import { SpaceFields } from '@/components/space-fields';
import { Button } from '@/components/ui/button';
import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useAddresses } from '@/hooks/use-addresses';
import { useTranslate } from '@/i18n';
import { MainLayout } from '@/layouts/main-layout';

export default function Create() {
    const t = useTranslate();
    const { adminSpaces } = useAddresses();

    return (
        <div className="flex max-w-lg flex-col gap-6">
            <PageHeader title={t('Create a space')} />
            <Form action={adminSpaces} method="post">
                {({ errors, processing }) => (
                    <div className="flex flex-col gap-5">
                        <SpaceFields errors={errors} />
                        <Field
                            label={t('Email of the manager')}
                            help={t('This person gets an invitation, then invites the others.')}
                            error={errors.manager_email}
                        >
                            {(control) => <Input {...control} type="email" name="manager_email" autoComplete="off" />}
                        </Field>
                        <div className="flex flex-wrap gap-2">
                            <Button type="submit" disabled={processing}>
                                {t('Create the space')}
                            </Button>
                            <Button asChild variant="outline">
                                <Link href={adminSpaces}>{t('Cancel')}</Link>
                            </Button>
                        </div>
                    </div>
                )}
            </Form>
        </div>
    );
}

Create.layout = (page: ReactElement) => <MainLayout>{page}</MainLayout>;
