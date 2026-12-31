import { Form } from '@inertiajs/react';

import { LanguageChoice } from '@/components/language-choice';
import { Button } from '@/components/ui/button';
import { Toaster } from '@/components/ui/toaster';
import { useFlashToast } from '@/hooks/use-flash-toast';
import { type Locale, useTranslate } from '@/i18n';
import { FormLayout } from '@/layouts/form-layout';

interface Props {
    language: Locale;
    action: string;
}

/** The first visit of a manager, until one of them has chosen the language of the space. */
export default function Language({ language, action }: Props) {
    const t = useTranslate();
    // People can arrive with a message, like the one about the space that they just left.
    useFlashToast();

    return (
        <FormLayout
            title={t('Language of the space')}
            description={t(
                'Everyone reads the pages and the emails of this space in this language. You can change it later, in the settings.',
            )}
        >
            <Form action={action} method="put">
                {({ errors, processing }) => (
                    <div className="flex flex-col gap-5">
                        <LanguageChoice label={t('Language')} selected={language} error={errors.language} />
                        <Button type="submit" disabled={processing}>
                            {t('Continue')}
                        </Button>
                    </div>
                )}
            </Form>
            <Toaster />
        </FormLayout>
    );
}
