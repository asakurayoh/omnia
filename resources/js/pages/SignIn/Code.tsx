import { Form, Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useAddresses } from '@/hooks/use-addresses';
import { useTranslate } from '@/i18n';
import { FormLayout } from '@/layouts/form-layout';

interface Props {
    email: string;
    remember: boolean;
}

export default function Code({ email, remember }: Props) {
    const t = useTranslate();
    const { signIn, signInCode } = useAddresses();

    return (
        <FormLayout title={t('Check your email')}>
            <div>
                <p className="font-semibold">{email}</p>
                <p className="text-muted-foreground">{t('If this address has access, a code was sent.')}</p>
            </div>

            <Form action={signInCode} method="post" resetOnError>
                {({ errors, processing }) => (
                    <div className="flex flex-col gap-4">
                        <Field
                            label={t('Code')}
                            help={t('The 6 digits of the email. They work for 10 minutes.')}
                            error={errors.code}
                        >
                            {(control) => (
                                <Input {...control} name="code" inputMode="numeric" autoComplete="one-time-code" />
                            )}
                        </Field>
                        <Button type="submit" disabled={processing}>
                            {t('Sign in')}
                        </Button>
                    </div>
                )}
            </Form>

            <Form action={signIn} method="post">
                {({ errors, processing }) => (
                    <div className="flex flex-col gap-1.5">
                        <input type="hidden" name="email" value={email} />
                        {remember && <input type="hidden" name="remember" value="1" />}
                        <Button type="submit" variant="outline" disabled={processing}>
                            {t('Send a new code')}
                        </Button>
                        {errors.email && (
                            <p role="alert" className="text-sm text-destructive">
                                {errors.email}
                            </p>
                        )}
                    </div>
                )}
            </Form>

            <Link href={signIn} className="inline-flex min-h-11 items-center underline underline-offset-4">
                {t('Use another address')}
            </Link>
        </FormLayout>
    );
}
