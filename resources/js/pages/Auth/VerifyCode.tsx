import { Head, Link } from '@inertiajs/react';
import { CheckIcon, RotateCwIcon } from 'lucide-react';
import { useEffect, useState } from 'react';

import { Form } from '@/components/form';
import { type Honeypot, HoneypotFields } from '@/components/honeypot-fields';
import { Button } from '@/components/ui/button';
import { CardContent, CardFooter } from '@/components/ui/card';
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { InputOTP, InputOTPGroup, InputOTPSlot } from '@/components/ui/input-otp';
import { Separator } from '@/components/ui/separator';
import { Spinner } from '@/components/ui/spinner';
import AuthLayout, { SignInHelpLink } from '@/layouts/auth-layout';
import { useTranslation } from '@/lib/i18n';

/**
 * Codes use letters and digits without look-alikes (0/O, 1/I/L), so those are never typed by mistake.
 * The server compares codes case-insensitively.
 */
const codeCharacter = /[A-HJKMNP-Z2-9]/i;

type Props = {
    email: string;
    expiresInMinutes: number;
    /** Seconds before another code may be sent. */
    resendIn: number;
    honeypot: Honeypot;
};

/** How long "New code sent" replaces the countdown. */
const SENT_NOTICE_MS = 3000;

/** Counts down from `seconds`, and starts over whenever `restart` changes. */
function useCountdown(seconds: number, restart: number): number {
    const [remaining, setRemaining] = useState(seconds);

    useEffect(() => {
        setRemaining(seconds);
        const interval = setInterval(() => setRemaining((value) => Math.max(0, value - 1)), 1000);

        return () => clearInterval(interval);
    }, [seconds, restart]);

    return remaining;
}

export default function VerifyCode({ email, expiresInMinutes, resendIn, honeypot }: Props) {
    const t = useTranslation();
    const [sentCount, setSentCount] = useState(0);
    const [justSent, setJustSent] = useState(false);
    const resendRemaining = useCountdown(resendIn, sentCount);

    useEffect(() => {
        if (!justSent) {
            return;
        }

        const timer = setTimeout(() => setJustSent(false), SENT_NOTICE_MS);

        return () => clearTimeout(timer);
    }, [justSent]);

    return (
        <AuthLayout
            logo
            title={t('code.title')}
            description={
                <>
                    <p>{t.rich('code.description', { email: <strong className="text-foreground">{email}</strong> })}</p>
                    <p>{t('code.only_existing')}</p>
                </>
            }
        >
            <Head title={t('code.title')} />
            <CardContent>
                <Form action="/login" method="post">
                    {({ errors, processing }) => (
                        <FieldGroup>
                            <Field data-invalid={!!errors.code}>
                                <FieldLabel htmlFor="code" className="sr-only">
                                    {t('code.label')}
                                </FieldLabel>
                                <InputOTP
                                    id="code"
                                    name="code"
                                    maxLength={6}
                                    pattern={codeCharacter}
                                    inputMode="text"
                                    autoCapitalize="characters"
                                    required
                                    autoFocus
                                    className="justify-center"
                                >
                                    <InputOTPGroup>
                                        {[0, 1, 2, 3, 4, 5].map((index) => (
                                            <InputOTPSlot
                                                key={index}
                                                index={index}
                                                className="size-11 text-lg uppercase"
                                            />
                                        ))}
                                    </InputOTPGroup>
                                </InputOTP>
                                <FieldDescription className="text-center">
                                    {t('code.expires', { minutes: expiresInMinutes })}
                                </FieldDescription>
                                <FieldError className="text-center">{t.message(errors.code)}</FieldError>
                            </Field>
                            <Button type="submit" disabled={processing}>
                                {processing && <Spinner data-icon="inline-start" />}
                                {t('code.submit')}
                            </Button>
                        </FieldGroup>
                    )}
                </Form>
            </CardContent>
            <CardFooter className="flex-col gap-3">
                <Form
                    action="/login/code"
                    method="post"
                    className="w-full"
                    options={{ preserveState: true }}
                    onSuccess={() => {
                        setSentCount((count) => count + 1);
                        setJustSent(true);
                    }}
                >
                    {({ errors, processing }) => (
                        <>
                            <input type="hidden" name="email" value={email} />
                            <HoneypotFields honeypot={honeypot} />
                            {errors.email && (
                                <p className="text-destructive mb-2 text-center text-sm">{t.message(errors.email)}</p>
                            )}
                            {justSent ? (
                                <p className="text-muted-foreground flex h-8 items-center justify-center gap-2 text-sm">
                                    <CheckIcon className="size-4" />
                                    {t('code.sent')}
                                </p>
                            ) : resendRemaining > 0 ? (
                                <p className="text-muted-foreground flex h-8 items-center justify-center text-sm">
                                    {t('code.resend_in', { seconds: resendRemaining })}
                                </p>
                            ) : (
                                <Button
                                    type="submit"
                                    variant="outline"
                                    size="sm"
                                    className="w-full"
                                    disabled={processing}
                                >
                                    {processing ? (
                                        <Spinner data-icon="inline-start" />
                                    ) : (
                                        <RotateCwIcon data-icon="inline-start" />
                                    )}
                                    {t('code.resend')}
                                </Button>
                            )}
                        </>
                    )}
                </Form>
                <Separator />
                <Button variant="link" size="sm" render={<Link href={`/login?email=${encodeURIComponent(email)}`} />}>
                    {t('code.other_email')}
                </Button>
                <SignInHelpLink />
            </CardFooter>
        </AuthLayout>
    );
}
