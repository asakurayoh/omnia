import { Head, Link, router, usePage } from '@inertiajs/react';
import { ArrowLeftIcon, ArrowRightIcon, CircleCheckIcon } from 'lucide-react';
import { type FormEvent, useEffect, useState } from 'react';

import { Form } from '@/components/form';
import { FieldHelp } from '@/components/field-help';
import { LanguageToggle } from '@/components/language-toggle';
import { Button } from '@/components/ui/button';
import { CardContent } from '@/components/ui/card';
import { Field, FieldError, FieldGroup, FieldLabel, FieldTitle } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import { useClearChangedErrors } from '@/hooks/use-form';
import { useShake } from '@/hooks/use-shake';
import { AuthCard, AuthShell } from '@/layouts/auth-layout';
import { type Locale, type Translate, translator } from '@/lib/i18n';
import type { SharedProps } from '@/types';

type Step = 'language' | 'administrator' | 'done';

type Props = {
    /** Set once setup succeeded, to show the confirmation. */
    completedEmail: string | null;
};

export default function Create({ completedEmail }: Props) {
    const { locale: appLocale, errors } = usePage<SharedProps & { errors: Record<string, string> }>().props;
    const [locale, setLocale] = useState<Locale>(appLocale);
    const [token, setToken] = useState('');
    const [administrator, setAdministrator] = useState<Administrator>({ name: '', email: '' });
    const [step, setStep] = useState<Step>(completedEmail ? 'done' : 'language');
    const t = translator(locale);
    // The token's error hides once the token changes, until the next answer from the server.
    const [tokenChanged, setTokenChanged] = useState(false);
    const tokenError = tokenChanged ? undefined : errors.token;
    useClearChangedErrors({ token }, { token: tokenError }, () => setTokenChanged(true));
    useEffect(() => router.on('finish', () => setTokenChanged(false)), []);

    // The token is checked on "Continue", and again on the final submit: there, a wrong one sends the user back.
    useEffect(() => {
        if (errors.token) {
            setStep('language');
        }
    }, [errors.token]);

    useEffect(() => {
        if (completedEmail) {
            setStep('done');
        }
    }, [completedEmail]);

    return (
        <AuthShell>
            <Head title={t('setup.title')} />
            {step === 'language' && (
                <LanguageStep
                    t={t}
                    locale={locale}
                    onLocaleChange={setLocale}
                    token={token}
                    onTokenChange={setToken}
                    tokenError={tokenError}
                    onContinue={() => setStep('administrator')}
                />
            )}
            {step === 'administrator' && (
                <AdministratorStep
                    t={t}
                    locale={locale}
                    token={token}
                    administrator={administrator}
                    onAdministratorChange={setAdministrator}
                    onBack={() => setStep('language')}
                />
            )}
            {step === 'done' && completedEmail && <DoneStep t={t} email={completedEmail} />}
        </AuthShell>
    );
}

type LanguageStepProps = {
    t: Translate;
    locale: Locale;
    onLocaleChange: (locale: Locale) => void;
    token: string;
    onTokenChange: (token: string) => void;
    tokenError?: string;
    onContinue: () => void;
};

function LanguageStep({ t, locale, onLocaleChange, token, onTokenChange, tokenError, onContinue }: LanguageStepProps) {
    const [checking, setChecking] = useState(false);
    const { shake, ...shaking } = useShake();

    const submit = (event: FormEvent) => {
        event.preventDefault();

        router.post(
            '/setup/token',
            { token },
            {
                preserveState: true,
                preserveScroll: true,
                onStart: () => setChecking(true),
                onFinish: () => setChecking(false),
                onSuccess: onContinue,
                onError: shake,
            },
        );
    };

    return (
        <AuthCard logo eyebrow={t('setup.step', { step: 1, total: 2 })} title={t('setup.title')}>
            <CardContent>
                <form onSubmit={submit}>
                    <FieldGroup>
                        <Field>
                            <FieldTitle id="locale-label">{t('setup.language')}</FieldTitle>
                            <LanguageToggle
                                value={locale}
                                onValueChange={onLocaleChange}
                                aria-labelledby="locale-label"
                            />
                        </Field>
                        <Field data-invalid={!!tokenError}>
                            <div className="flex items-center gap-1.5">
                                <FieldLabel htmlFor="token" required>
                                    {t('setup.token')}
                                </FieldLabel>
                                <FieldHelp label={t('common.help')}>
                                    {t.rich('setup.token_help', {
                                        command: (
                                            <code className="text-foreground">sudo -u omnia ./omnia setup:token</code>
                                        ),
                                    })}
                                </FieldHelp>
                            </div>
                            <Input
                                id="token"
                                value={token}
                                onChange={(event) => onTokenChange(event.target.value)}
                                autoComplete="off"
                                spellCheck={false}
                                className="font-mono"
                                required
                                aria-invalid={!!tokenError}
                            />
                            <FieldError>{t.message(tokenError)}</FieldError>
                        </Field>
                        <Button type="submit" disabled={checking || !token.trim()} {...shaking}>
                            {t('common.continue')}
                            {checking ? <Spinner data-icon="inline-end" /> : <ArrowRightIcon data-icon="inline-end" />}
                        </Button>
                    </FieldGroup>
                </form>
            </CardContent>
        </AuthCard>
    );
}

type Administrator = { name: string; email: string };

type AdministratorStepProps = {
    t: Translate;
    locale: Locale;
    token: string;
    /** Kept by the page, so going back to fix the token doesn't lose what was typed. */
    administrator: Administrator;
    onAdministratorChange: (administrator: Administrator) => void;
    onBack: () => void;
};

function AdministratorStep({ t, locale, token, administrator, onAdministratorChange, onBack }: AdministratorStepProps) {
    const { shake, ...shaking } = useShake();
    const complete = administrator.name.trim() !== '' && administrator.email.trim() !== '';

    return (
        <AuthCard
            logo
            eyebrow={
                <div className="relative w-full">
                    <Button
                        variant="ghost"
                        size="icon"
                        className="absolute top-1/2 left-0 size-7 -translate-y-1/2"
                        aria-label={t('common.back')}
                        onClick={onBack}
                    >
                        <ArrowLeftIcon />
                    </Button>
                    {t('setup.step', { step: 2, total: 2 })}
                </div>
            }
            title={t('setup.administrator')}
        >
            <CardContent>
                <Form action="/setup" method="post" options={{ preserveState: true }} onError={shake}>
                    {({ errors, processing }) => (
                        <FieldGroup>
                            <input type="hidden" name="locale" value={locale} />
                            <input type="hidden" name="token" value={token} />
                            <Field data-invalid={!!errors.name}>
                                <FieldLabel htmlFor="name" required>
                                    {t('setup.name')}
                                </FieldLabel>
                                <Input
                                    id="name"
                                    name="name"
                                    value={administrator.name}
                                    onChange={(event) =>
                                        onAdministratorChange({ ...administrator, name: event.target.value })
                                    }
                                    autoComplete="name"
                                    required
                                    autoFocus
                                    aria-invalid={!!errors.name}
                                />
                                <FieldError>{t.message(errors.name)}</FieldError>
                            </Field>
                            <Field data-invalid={!!errors.email}>
                                <FieldLabel htmlFor="email" required>
                                    {t('common.email')}
                                </FieldLabel>
                                <Input
                                    id="email"
                                    name="email"
                                    value={administrator.email}
                                    onChange={(event) =>
                                        onAdministratorChange({ ...administrator, email: event.target.value })
                                    }
                                    type="email"
                                    autoComplete="email"
                                    required
                                    aria-invalid={!!errors.email}
                                />
                                <FieldError>{t.message(errors.email)}</FieldError>
                            </Field>
                            <Button type="submit" disabled={processing || !complete} {...shaking}>
                                {t('setup.submit')}
                                {processing ? (
                                    <Spinner data-icon="inline-end" />
                                ) : (
                                    <ArrowRightIcon data-icon="inline-end" />
                                )}
                            </Button>
                        </FieldGroup>
                    )}
                </Form>
            </CardContent>
        </AuthCard>
    );
}

type DoneStepProps = {
    t: Translate;
    email: string;
};

function DoneStep({ t, email }: DoneStepProps) {
    return (
        <AuthCard
            icon={<CircleCheckIcon aria-hidden className="size-10" />}
            title={t('setup.done_title')}
            description={
                <>
                    <p>{t('setup.done_ready')}</p>
                    <p>
                        {t('setup.done_sign_in')}
                        <br />
                        <strong className="text-foreground">{email}</strong>
                    </p>
                </>
            }
        >
            <CardContent>
                <Button className="w-full" render={<Link href={`/login?email=${encodeURIComponent(email)}`} />}>
                    {t('setup.go_to_login')}
                </Button>
            </CardContent>
        </AuthCard>
    );
}
