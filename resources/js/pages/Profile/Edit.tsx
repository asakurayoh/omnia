import { Head, router } from '@inertiajs/react';
import { MailIcon } from 'lucide-react';

import { Form } from '@/components/form';
import { FieldHelp } from '@/components/field-help';
import { PictureCard } from '@/components/profile/picture-card';
import { SaveButton } from '@/components/save-button';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useShake } from '@/hooks/use-shake';
import { appLayout } from '@/layouts/page-layouts';
import { useTranslation } from '@/lib/i18n';

type Props = {
    name: string;
    email: string;
    /** The address asked for, until its link is used, the request cancelled or the link expired. */
    pendingEmail: string | null;
    /** Whether emails reach people, so that a link can confirm a new address. */
    emailChangeable: boolean;
};

export default function Edit({ name, email, pendingEmail, emailChangeable }: Props) {
    const t = useTranslation();
    const { shake, ...shaking } = useShake();

    return (
        <>
            <Head title={t('profile.title')} />
            <div className="flex flex-col gap-1">
                <h1 className="text-2xl font-semibold">{t('profile.title')}</h1>
                <p className="text-muted-foreground">{t('profile.description')}</p>
            </div>
            {pendingEmail && <PendingEmail email={pendingEmail} />}
            <Card>
                <CardHeader>
                    <CardTitle>{t('profile.identity')}</CardTitle>
                </CardHeader>
                <CardContent>
                    {/* Remounted on new values, so the fields show what is saved, not what was typed. */}
                    <Form
                        key={`${name}|${email}|${pendingEmail}`}
                        action="/profile"
                        method="put"
                        onError={shake}
                        // A new save hides a shake still playing, which then never ends on its own.
                        onStart={shaking.onAnimationEnd}
                        className="flex flex-col gap-6"
                    >
                        {({ errors, processing, isDirty }) => (
                            <>
                                <FieldGroup>
                                    <Field data-invalid={!!errors.name}>
                                        <FieldLabel htmlFor="name" required>
                                            {t('profile.name')}
                                        </FieldLabel>
                                        <Input
                                            id="name"
                                            name="name"
                                            defaultValue={name}
                                            autoComplete="name"
                                            required
                                            aria-invalid={!!errors.name}
                                        />
                                        <FieldError>{t.message(errors.name)}</FieldError>
                                    </Field>
                                    <Field data-invalid={!!errors.email}>
                                        <div className="flex items-center gap-1.5">
                                            <FieldLabel htmlFor="email" required>
                                                {t('common.email')}
                                            </FieldLabel>
                                            <FieldHelp label={t('common.help')}>
                                                {emailChangeable
                                                    ? t('profile.email_help')
                                                    : t('profile.email_unchangeable')}
                                            </FieldHelp>
                                        </div>
                                        <Input
                                            id="email"
                                            name="email"
                                            type="email"
                                            defaultValue={email}
                                            autoComplete="email"
                                            required
                                            readOnly={!emailChangeable}
                                            aria-invalid={!!errors.email}
                                        />
                                        <FieldError>{t.message(errors.email)}</FieldError>
                                    </Field>
                                </FieldGroup>
                                <div>
                                    <SaveButton processing={processing} changed={isDirty} shaking={shaking} />
                                </div>
                            </>
                        )}
                    </Form>
                </CardContent>
            </Card>
            <PictureCard />
        </>
    );
}

Edit.layout = appLayout;

/** The new address waiting for its link to be used, with a way to cancel the change. */
function PendingEmail({ email }: { email: string }) {
    const t = useTranslation();

    return (
        <Alert>
            <MailIcon />
            <AlertTitle>{t('profile.pending_title')}</AlertTitle>
            <AlertDescription>
                <p>{t.boldMessage('profile.pending_description', { email })}</p>
                <Button
                    variant="outline"
                    size="sm"
                    className="mt-2"
                    onClick={() => router.delete('/profile/pending-email', { preserveScroll: true })}
                >
                    {t('profile.cancel_change')}
                </Button>
            </AlertDescription>
        </Alert>
    );
}
