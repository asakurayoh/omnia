import { Form } from '@inertiajs/react';
import type { ReactElement } from 'react';

import { LanguageChoice } from '@/components/language-choice';
import { PageHeader } from '@/components/page-header';
import { Button } from '@/components/ui/button';
import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { type Locale, useTranslate } from '@/i18n';
import { SpaceLayout } from '@/layouts/space-layout';

interface Props {
    name: string;
    address: string;
    language: Locale;
    action: string;
}

export default function Settings({ name, address, language, action }: Props) {
    const t = useTranslate();

    return (
        <div className="flex max-w-lg flex-col gap-6">
            <PageHeader title={t('Settings')} />
            <Form action={action} method="put">
                {({ errors, processing }) => (
                    <div className="flex flex-col gap-5">
                        <Field label={t('Name of the space')} error={errors.name}>
                            {(control) => <Input {...control} name="name" autoComplete="off" defaultValue={name} />}
                        </Field>
                        <dl className="flex flex-col gap-1.5">
                            <dt className="text-sm font-semibold">{t('Address')}</dt>
                            <dd className="wrap-anywhere">{address}</dd>
                            <dd className="text-sm text-muted-foreground">{t('Only a superadmin can change it.')}</dd>
                        </dl>
                        <LanguageChoice
                            label={t('Language of the space')}
                            selected={language}
                            error={errors.language}
                        />
                        <Button type="submit" disabled={processing} className="self-start">
                            {t('Save')}
                        </Button>
                    </div>
                )}
            </Form>
        </div>
    );
}

Settings.layout = (page: ReactElement) => <SpaceLayout>{page}</SpaceLayout>;
