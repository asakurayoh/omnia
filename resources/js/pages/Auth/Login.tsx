import { Head, usePage } from '@inertiajs/react';
import { InfoIcon, MailIcon } from 'lucide-react';

import { Form } from '@/components/form';
import { GoogleIcon } from '@/components/google-icon';
import { type Honeypot, HoneypotFields } from '@/components/honeypot-fields';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { CardContent, CardFooter } from '@/components/ui/card';
import { Field, FieldError, FieldGroup, FieldLabel, FieldSeparator } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import AuthLayout, { SignInHelpLink } from '@/layouts/auth-layout';
import { useTranslation } from '@/lib/i18n';
import type { SharedProps } from '@/types';

type Props = {
    googleEnabled: boolean;
    codeEnabled: boolean;
    email: string | null;
    honeypot: Honeypot | null;
};

export default function Login({ googleEnabled, codeEnabled, email, honeypot }: Props) {
    const { status } = usePage<SharedProps>().props;
    const t = useTranslation();

    return (
        <AuthLayout logo title={t('login.title')}>
            <Head title={t('login.title')} />
            <CardContent>
                <FieldGroup>
                    {status && (
                        <Alert>
                            <InfoIcon />
                            <AlertDescription>{t.message(status)}</AlertDescription>
                        </Alert>
                    )}

                    {googleEnabled && (
                        <Field>
                            {/* A full page load: the browser has to leave the app for Google's consent screen. */}
                            <Button variant="outline" render={<a href="/auth/google/redirect" />}>
                                <GoogleIcon data-icon="inline-start" />
                                {t('login.google')}
                            </Button>
                        </Field>
                    )}

                    {googleEnabled && codeEnabled && <FieldSeparator>{t('login.or')}</FieldSeparator>}

                    {codeEnabled && (
                        <Form action="/login/code" method="post">
                            {({ errors, processing }) => (
                                <FieldGroup>
                                    {honeypot && <HoneypotFields honeypot={honeypot} />}
                                    <Field data-invalid={!!errors.email}>
                                        <FieldLabel htmlFor="email" required>
                                            {t('common.email')}
                                        </FieldLabel>
                                        <Input
                                            id="email"
                                            name="email"
                                            type="email"
                                            autoComplete="email"
                                            defaultValue={email ?? ''}
                                            required
                                            aria-invalid={!!errors.email}
                                        />
                                        <FieldError>{t.message(errors.email)}</FieldError>
                                    </Field>
                                    <Button type="submit" disabled={processing}>
                                        {processing ? (
                                            <Spinner data-icon="inline-start" />
                                        ) : (
                                            <MailIcon data-icon="inline-start" />
                                        )}
                                        {t('login.send_code')}
                                    </Button>
                                </FieldGroup>
                            )}
                        </Form>
                    )}

                    {!googleEnabled && !codeEnabled && (
                        <Alert variant="destructive">
                            <InfoIcon />
                            <AlertTitle>{t('login.unavailable_title')}</AlertTitle>
                            <AlertDescription>
                                {t.rich('login.unavailable', {
                                    command: <code>sudo -u omnia ./omnia google:configure</code>,
                                })}
                            </AlertDescription>
                        </Alert>
                    )}
                </FieldGroup>
            </CardContent>
            <CardFooter className="justify-center">
                <SignInHelpLink />
            </CardFooter>
        </AuthLayout>
    );
}
