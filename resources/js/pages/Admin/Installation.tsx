import { Form, Head, usePage } from '@inertiajs/react';
import type { ReactElement } from 'react';

import { LanguageChoice } from '@/components/language-choice';
import { PageHeader } from '@/components/page-header';
import { Button } from '@/components/ui/button';
import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useAddresses } from '@/hooks/use-addresses';
import { type Locale, useTranslate } from '@/i18n';
import { MainLayout } from '@/layouts/main-layout';

interface Props {
    name: string;
    language: Locale;
}

export default function Installation({ name, language }: Props) {
    const t = useTranslate();
    const { adminInstallation } = useAddresses();
    const { siteName } = usePage<{ siteName: string }>().props;

    return (
        <div className="flex max-w-lg flex-col gap-6">
            {/* Saving stays at the same address, so the title of the server wouldn't show the new name. */}
            <Head title={`${t('Installation settings')} · ${siteName}`} />
            <PageHeader title={t('Installation settings')} />
            <Form action={adminInstallation} method="put">
                {({ errors, processing }) => (
                    <div className="flex flex-col items-start gap-5">
                        <div className="w-full">
                            <Field
                                label={t('Name of the main site')}
                                help={t('It appears in the tabs of the browser and as the sender of the emails.')}
                                error={errors.name}
                            >
                                {(control) => <Input {...control} name="name" autoComplete="off" defaultValue={name} />}
                            </Field>
                        </div>
                        <LanguageChoice
                            label={t('Language of the main site')}
                            selected={language}
                            error={errors.language}
                        />
                        <Button type="submit" disabled={processing}>
                            {t('Save')}
                        </Button>
                    </div>
                )}
            </Form>
        </div>
    );
}

Installation.layout = (page: ReactElement) => <MainLayout>{page}</MainLayout>;
