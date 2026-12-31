import { Form } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useAddresses } from '@/hooks/use-addresses';
import { useTranslate } from '@/i18n';
import { FormLayout } from '@/layouts/form-layout';

export default function Email() {
    const t = useTranslate();
    const { signIn } = useAddresses();

    return (
        <FormLayout title={t('Sign in')}>
            <Form action={signIn} method="post">
                {({ errors, processing }) => (
                    <div className="flex flex-col gap-4">
                        <Field label={t('Email')} error={errors.email}>
                            {(control) => <Input {...control} type="email" name="email" autoComplete="email" />}
                        </Field>
                        <label className="flex min-h-11 cursor-pointer items-center gap-2 lg:min-h-9">
                            <input type="checkbox" name="remember" value="1" className="size-4 accent-primary" />
                            {t('Stay signed in')}
                        </label>
                        <Button type="submit" disabled={processing}>
                            {t('Get a code')}
                        </Button>
                    </div>
                )}
            </Form>
        </FormLayout>
    );
}
