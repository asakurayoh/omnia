import { Form, Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useAddresses } from '@/hooks/use-addresses';
import { useTranslate } from '@/i18n';
import { FormLayout } from '@/layouts/form-layout';

interface Props {
    /** Whether this browser already asked for a code, which still works. */
    pending: boolean;
}

export default function Email({ pending }: Props) {
    const t = useTranslate();
    const { signIn, signInCode } = useAddresses();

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

            {pending && (
                <Link href={signInCode} className="inline-flex min-h-11 items-center underline underline-offset-4">
                    {t('I already have a code')}
                </Link>
            )}
        </FormLayout>
    );
}
