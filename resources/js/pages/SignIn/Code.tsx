import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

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
    // How many new codes were sent. As a key, it empties the form and clears the error of the previous code.
    const [resent, setResent] = useState(0);

    return (
        <FormLayout title={t('Check your email')}>
            <div>
                <p className="font-semibold">{email}</p>
                <div role="status" className="text-muted-foreground">
                    <p key={resent}>
                        {resent > 0
                            ? t('If this address has access, a new code was sent.')
                            : t('If this address has access, a code was sent.')}
                    </p>
                </div>
            </div>

            <Form key={resent} action={signInCode} method="post" resetOnError>
                {({ errors, processing }) => (
                    <div className="flex flex-col gap-4">
                        <Field
                            label={t('Code')}
                            help={t('The 6 letters and digits of the email. They work for 10 minutes.')}
                            error={errors.code}
                        >
                            {(control) => (
                                <Input
                                    {...control}
                                    name="code"
                                    autoComplete="one-time-code"
                                    autoCapitalize="characters"
                                    autoCorrect="off"
                                    spellCheck={false}
                                    className="uppercase"
                                />
                            )}
                        </Field>
                        <Button type="submit" disabled={processing}>
                            {t('Sign in')}
                        </Button>
                    </div>
                )}
            </Form>

            <Form action={signIn} method="post" onSuccess={() => setResent((count) => count + 1)}>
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
