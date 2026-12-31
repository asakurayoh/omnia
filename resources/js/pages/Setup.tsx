import { Form, usePage } from '@inertiajs/react';

import { LanguageChoice } from '@/components/language-choice';
import { Button } from '@/components/ui/button';
import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { type Locale, useTranslate } from '@/i18n';
import { FormLayout } from '@/layouts/form-layout';

export default function Setup() {
    const t = useTranslate();
    const { locale } = usePage<{ locale: Locale }>().props;

    return (
        <FormLayout
            title={t('Set up Omnia')}
            description={t('Create the first account, which manages the whole installation.')}
        >
            <Form action="/setup" method="post">
                {({ errors, processing }) => (
                    <div className="flex flex-col gap-5">
                        <Field
                            label={t('Setup token')}
                            help={t('To show it, run setup:token on the server.')}
                            error={errors.token}
                        >
                            {(control) => <Input {...control} name="token" autoComplete="off" spellCheck={false} />}
                        </Field>

                        <LanguageChoice
                            label={t('Language of the main site')}
                            selected={locale}
                            error={errors.language}
                        />

                        <Field label={t('Your name')} error={errors.name}>
                            {(control) => <Input {...control} name="name" autoComplete="name" />}
                        </Field>

                        <Field
                            label={t('Your email')}
                            help={t('You will sign in with a code sent to this address.')}
                            error={errors.email}
                        >
                            {(control) => <Input {...control} type="email" name="email" autoComplete="email" />}
                        </Field>

                        <Button type="submit" disabled={processing}>
                            {t('Finish the setup')}
                        </Button>
                    </div>
                )}
            </Form>
        </FormLayout>
    );
}
