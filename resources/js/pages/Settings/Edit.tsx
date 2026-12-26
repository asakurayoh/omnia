import { Head, router } from '@inertiajs/react';
import { ExternalLinkIcon, TriangleAlertIcon } from 'lucide-react';
import { toast } from '@ui-sdk/react/toast';
import { useState } from 'react';

import { CopyField } from '@/components/copy-field';
import { DeleteDialog } from '@/components/delete-dialog';
import { Form } from '@/components/form';
import { FormDialogBody, FormDialogContent, FormDialogFooter } from '@/components/form-dialog';
import { LanguageToggle } from '@/components/language-toggle';
import { SaveButton } from '@/components/save-button';
import { Alert, AlertDescription } from '@/components/ui/alert';
import {
    AlertDialog,
    AlertDialogClose,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Dialog, DialogClose, DialogTrigger } from '@/components/ui/dialog';
import {
    Field,
    FieldContent,
    FieldDescription,
    FieldError,
    FieldGroup,
    FieldLabel,
    FieldLegend,
    FieldSeparator,
    FieldSet,
    FieldTitle,
} from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useShake } from '@/hooks/use-shake';
import { appLayout } from '@/layouts/page-layouts';
import { type Locale, useTranslation } from '@/lib/i18n';
import { bodyContainer } from '@/lib/utils';

type Google = {
    clientId: string | null;
    hasSecret: boolean;
    domain: string | null;
    callbackUrl: string;
};

type Props = {
    locale: Locale;
    google: Google;
    assistantsEnabled: boolean;
};

export default function Edit({ locale, google, assistantsEnabled }: Props) {
    const t = useTranslation();

    return (
        <>
            <Head title={t('settings.title')} />
            <div className="flex flex-col gap-1">
                <h1 className="text-2xl font-semibold">{t('settings.title')}</h1>
                <p className="text-muted-foreground">{t('settings.description')}</p>
            </div>
            <Card>
                <CardContent>
                    <FieldGroup>
                        <LanguageSetting locale={locale} />
                        <FieldSeparator />
                        <GoogleSetting google={google} />
                        <FieldSeparator />
                        <AssistantsSetting enabled={assistantsEnabled} />
                    </FieldGroup>
                </CardContent>
            </Card>
        </>
    );
}

Edit.layout = appLayout;

/** Saves the language as soon as another one is picked: the whole interface then switches to it. */
function LanguageSetting({ locale }: { locale: Locale }) {
    const t = useTranslation();
    // Shown at once, before the server answers, and put back if it refuses.
    const [language, setLanguage] = useState(locale);
    const [savedLocale, setSavedLocale] = useState(locale);

    if (locale !== savedLocale) {
        setSavedLocale(locale);
        setLanguage(locale);
    }

    // A new visit cancels the one still in flight, so only the last language picked is saved.
    const save = (picked: Locale) => {
        setLanguage(picked);
        router.put(
            '/settings/general',
            { locale: picked },
            {
                preserveScroll: true,
                onError: (errors) => {
                    setLanguage(locale);
                    toast.error(t.message(errors.locale) ?? t('errors.invalid'));
                },
            },
        );
    };

    return (
        <Field orientation="responsive">
            <FieldContent>
                <FieldTitle id="locale-label">{t('setup.language')}</FieldTitle>
                <FieldDescription>{t('settings.language_description')}</FieldDescription>
            </FieldContent>
            <LanguageToggle value={language} onValueChange={save} aria-labelledby="locale-label" />
        </Field>
    );
}

/** Shows whether Google sign-in is on; its client is set up in a dialog. */
function GoogleSetting({ google }: { google: Google }) {
    const t = useTranslation();
    const enabled = !!google.clientId && google.hasSecret;
    const configured = !!google.clientId || google.hasSecret || !!google.domain;
    const [open, setOpen] = useState(false);

    return (
        <Field orientation="responsive">
            <FieldContent>
                <FieldTitle>
                    {t('settings.google')}
                    <Badge variant={enabled ? 'default' : 'secondary'}>
                        {enabled ? t('settings.google_enabled') : t('settings.google_disabled')}
                    </Badge>
                </FieldTitle>
                <FieldDescription>{t('settings.google_description')}</FieldDescription>
            </FieldContent>
            <div className="flex gap-2">
                <Dialog open={open} onOpenChange={setOpen}>
                    <DialogTrigger render={<Button variant="outline" />}>{t('settings.configure')}</DialogTrigger>
                    <FormDialogContent
                        title={t('settings.google')}
                        description={t('settings.google_description')}
                        className="sm:max-w-xl"
                    >
                        <GoogleForm google={google} onSaved={() => setOpen(false)} />
                    </FormDialogContent>
                </Dialog>
                {configured && <TurnOffGoogle />}
            </div>
        </Field>
    );
}

/** Closing the dialog unmounts this form, so it opens again on the saved values, without the secret. */
function GoogleForm({ google, onSaved }: { google: Google; onSaved: () => void }) {
    const t = useTranslation();
    const { shake, ...shaking } = useShake();
    // Saved empty, the form leaves Google sign-in off; anything in it needs the whole client.
    const [filled, setFilled] = useState(!!google.clientId || !!google.domain);
    const secretRequired = filled && !google.hasSecret;

    return (
        <Form
            action="/settings/google"
            method="put"
            onSuccess={onSaved}
            onError={shake}
            // A new save hides a shake still playing, which then never ends on its own.
            onStart={shaking.onAnimationEnd}
            onChange={(event) =>
                setFilled(
                    [...new FormData(event.currentTarget).values()].some(
                        (value) => typeof value === 'string' && value.trim() !== '',
                    ),
                )
            }
            className="flex min-h-0 flex-1 flex-col"
        >
            {({ errors, processing, isDirty }) => (
                <>
                    <FormDialogBody>
                        <FieldGroup>
                            <FieldSet>
                                <FieldLegend>{t('settings.google_credentials')}</FieldLegend>
                                <FieldDescription>
                                    {t('settings.google_credentials_description')}
                                    <br />
                                    <GoogleSteps callbackUrl={google.callbackUrl} />
                                </FieldDescription>
                                <FieldGroup>
                                    <Field data-invalid={!!errors.client_id}>
                                        <FieldLabel htmlFor="client_id" required={filled}>
                                            {t('settings.client_id')}
                                        </FieldLabel>
                                        <Input
                                            id="client_id"
                                            name="client_id"
                                            defaultValue={google.clientId ?? ''}
                                            autoComplete="off"
                                            spellCheck={false}
                                            className="font-mono"
                                            aria-required={filled}
                                            aria-invalid={!!errors.client_id}
                                        />
                                        <FieldError>{t.message(errors.client_id)}</FieldError>
                                    </Field>
                                    <Field data-invalid={!!errors.client_secret}>
                                        <FieldLabel htmlFor="client_secret" required={secretRequired}>
                                            {t('settings.client_secret')}
                                        </FieldLabel>
                                        <Input
                                            id="client_secret"
                                            name="client_secret"
                                            type="password"
                                            autoComplete="off"
                                            placeholder={google.hasSecret ? '••••••••••••' : undefined}
                                            aria-required={secretRequired}
                                            aria-invalid={!!errors.client_secret}
                                        />
                                        <FieldDescription>
                                            {google.hasSecret
                                                ? t('settings.client_secret_set')
                                                : t('settings.client_secret_help')}
                                        </FieldDescription>
                                        <FieldError>{t.message(errors.client_secret)}</FieldError>
                                    </Field>
                                    <Field data-invalid={!!errors.domain}>
                                        <FieldLabel htmlFor="domain">{t('settings.domain')}</FieldLabel>
                                        <Input
                                            id="domain"
                                            name="domain"
                                            defaultValue={google.domain ?? ''}
                                            placeholder="example.com"
                                            autoComplete="off"
                                            spellCheck={false}
                                            aria-invalid={!!errors.domain}
                                        />
                                        <FieldDescription>{t('settings.domain_help')}</FieldDescription>
                                        <FieldError>{t.message(errors.domain)}</FieldError>
                                    </Field>
                                </FieldGroup>
                            </FieldSet>
                        </FieldGroup>
                    </FormDialogBody>
                    <FormDialogFooter>
                        <SaveButton processing={processing} changed={isDirty} shaking={shaking} />
                        <DialogClose render={<Button type="button" variant="outline" />}>
                            {t('common.cancel')}
                        </DialogClose>
                    </FormDialogFooter>
                </>
            )}
        </Form>
    );
}

/** The steps to create the OAuth client in the Google Cloud console, in a dialog over the Google sign-in dialog. */
function GoogleSteps({ callbackUrl }: { callbackUrl: string }) {
    const t = useTranslation();

    return (
        // Rendered at the end of the body, out of the form and the muted description it opens from.
        <Dialog container={bodyContainer()}>
            <DialogTrigger render={<Button type="button" variant="link" className="h-auto p-0 underline" />}>
                {t('settings.google_how')}
            </DialogTrigger>
            <FormDialogContent
                title={t('settings.google_create')}
                description={t('settings.google_create_description')}
                className="sm:max-w-xl"
            >
                <FormDialogBody>
                    <ol className="list-decimal space-y-4 pl-5 text-sm">
                        <li className="space-y-2">
                            <p>{t('settings.google_step_1')}</p>
                            <Button
                                variant="outline"
                                render={
                                    <a
                                        href="https://console.cloud.google.com/apis/credentials"
                                        target="_blank"
                                        rel="noreferrer"
                                    />
                                }
                            >
                                {t('settings.google_console')}
                                <ExternalLinkIcon data-icon="inline-end" />
                            </Button>
                        </li>
                        <li>{t('settings.google_step_2')}</li>
                        <li>{t('settings.google_step_3')}</li>
                        <li>{t('settings.google_step_4')}</li>
                        <li className="space-y-2">
                            <p>{t('settings.google_step_5')}</p>
                            <CopyField value={callbackUrl} label={t('settings.callback_url')} />
                        </li>
                        <li>{t('settings.google_step_6')}</li>
                    </ol>
                </FormDialogBody>
                <FormDialogFooter>
                    <DialogClose render={<Button type="button" />}>{t('common.done')}</DialogClose>
                </FormDialogFooter>
            </FormDialogContent>
        </Dialog>
    );
}

/** Asks before turning Google sign-in off, since its saved client is erased. */
function TurnOffGoogle() {
    const t = useTranslation();

    return (
        <AlertDialog
            onOpenChange={(open, details) => {
                if (!open && details.returnValue === 'confirm') {
                    router.delete('/settings/google', { preserveScroll: true });
                }
            }}
        >
            <AlertDialogTrigger render={<Button type="button" variant="destructive" />}>
                {t('settings.google_turn_off')}
            </AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>{t('settings.google_turn_off_title')}</AlertDialogTitle>
                    <AlertDialogDescription>{t('settings.google_turn_off_description')}</AlertDialogDescription>
                </AlertDialogHeader>
                <Alert variant="destructive">
                    <TriangleAlertIcon />
                    <AlertDescription>{t('settings.google_turn_off_warning')}</AlertDescription>
                </Alert>
                <AlertDialogFooter>
                    <AlertDialogClose render={<Button type="button" variant="outline" />}>
                        {t('common.cancel')}
                    </AlertDialogClose>
                    <AlertDialogClose render={<Button type="button" variant="destructive" />} value="confirm">
                        {t('settings.google_turn_off')}
                    </AlertDialogClose>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}

/** Turning assistants off asks first, since it stops everyone's at once. */
function AssistantsSetting({ enabled }: { enabled: boolean }) {
    const t = useTranslation();
    const [confirming, setConfirming] = useState(false);
    const save = (turnedOn: boolean) =>
        router.put('/settings/assistants', { enabled: turnedOn }, { preserveScroll: true });

    return (
        <Field orientation="responsive">
            <FieldContent>
                <FieldTitle>
                    {t('assistants.title')}
                    <Badge variant={enabled ? 'default' : 'secondary'}>
                        {t(enabled ? 'settings.assistants_on' : 'settings.assistants_off')}
                    </Badge>
                </FieldTitle>
                <FieldDescription>{t('settings.assistants_description')}</FieldDescription>
            </FieldContent>
            <div className="flex">
                {enabled ? (
                    <Button variant="destructive" onClick={() => setConfirming(true)}>
                        {t('settings.assistants_turn_off')}
                    </Button>
                ) : (
                    <Button variant="outline" onClick={() => save(true)}>
                        {t('settings.assistants_turn_on')}
                    </Button>
                )}
            </div>
            <DeleteDialog
                target={confirming || null}
                title={() => t('settings.assistants_turn_off_title')}
                description={() => t('settings.assistants_turn_off_description')}
                confirmLabel={t('settings.assistants_turn_off')}
                onOpenChange={setConfirming}
                onConfirm={() => save(false)}
            />
        </Field>
    );
}
