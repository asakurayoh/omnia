import { Form, usePage } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { type Locale, useTranslate } from '@/i18n';
import { FormLayout } from '@/layouts/form-layout';

const languages = { fr: 'Français', en: 'English' } as const;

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

                        <fieldset
                            role="radiogroup"
                            aria-invalid={errors.language ? true : undefined}
                            aria-describedby={errors.language ? 'language-error' : undefined}
                        >
                            <legend className="text-sm font-semibold">{t('Language of the main site')}</legend>
                            <div className="flex gap-6">
                                {(['fr', 'en'] as const).map((language) => (
                                    <label
                                        key={language}
                                        lang={language}
                                        className="flex min-h-11 cursor-pointer items-center gap-2 lg:min-h-9"
                                    >
                                        <input
                                            type="radio"
                                            name="language"
                                            value={language}
                                            defaultChecked={language === locale}
                                            className="size-4 accent-primary"
                                        />
                                        {languages[language]}
                                    </label>
                                ))}
                            </div>
                            {errors.language && (
                                <p id="language-error" className="text-sm text-destructive">
                                    {errors.language}
                                </p>
                            )}
                        </fieldset>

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
