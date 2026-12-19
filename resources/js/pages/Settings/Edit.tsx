import { Form, Head, router } from '@inertiajs/react';
import { CopyIcon, ExternalLinkIcon, TriangleAlertIcon } from 'lucide-react';
import { toast } from '@ui-sdk/react/toast';
import { useState } from 'react';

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
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import {
    Field,
    FieldDescription,
    FieldError,
    FieldGroup,
    FieldLabel,
    FieldLegend,
    FieldSeparator,
    FieldSet,
} from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Spinner } from '@/components/ui/spinner';
import { useMinimumDuration } from '@/hooks/use-minimum-duration';
import AppLayout from '@/layouts/app-layout';
import { type Locale, locales, useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';

type Google = {
    clientId: string | null;
    hasSecret: boolean;
    domain: string | null;
    callbackUrl: string;
};

type Props = {
    locale: Locale;
    google: Google;
};

const languages = Object.entries(locales).map(([value, label]) => ({ value, label }));

export default function Edit({ locale, google }: Props) {
    const t = useTranslation();

    return (
        <AppLayout>
            <Head title={t('settings.title')} />
            <div className="flex flex-col gap-1">
                <h1 className="text-2xl font-semibold">{t('settings.title')}</h1>
                <p className="text-muted-foreground">{t('settings.description')}</p>
            </div>
            <GeneralSettings locale={locale} />
            <GoogleSettings google={google} />
        </AppLayout>
    );
}

/** The save button. While saving, and for at least 200 ms, a spinner replaces its label without changing its size. */
function SaveButton({ processing }: { processing: boolean }) {
    const t = useTranslation();
    const saving = useMinimumDuration(processing, 200);

    return (
        <Button type="submit" disabled={saving} className="relative">
            <span className={cn(saving && 'invisible')}>{t('common.save')}</span>
            {saving && (
                <span className="absolute inset-0 flex items-center justify-center">
                    <Spinner />
                </span>
            )}
        </Button>
    );
}

function GeneralSettings({ locale }: { locale: Locale }) {
    const t = useTranslation();
    const [language, setLanguage] = useState<Locale>(locale);

    return (
        <Card>
            <CardHeader className="border-b pb-6">
                <CardTitle>{t('settings.general')}</CardTitle>
                <CardDescription>{t('settings.general_description')}</CardDescription>
            </CardHeader>
            <Form action="/settings/general" method="put">
                {({ processing }) => (
                    <>
                        <CardContent>
                            <Field className="max-w-xs">
                                <FieldLabel htmlFor="locale">{t('setup.language')}</FieldLabel>
                                <Select
                                    name="locale"
                                    items={languages}
                                    value={language}
                                    onValueChange={(value) => setLanguage(value as Locale)}
                                >
                                    <SelectTrigger id="locale" className="w-full">
                                        <SelectValue />
                                    </SelectTrigger>
                                    <SelectContent>
                                        <SelectGroup>
                                            {languages.map((item) => (
                                                <SelectItem key={item.value} value={item.value}>
                                                    {item.label}
                                                </SelectItem>
                                            ))}
                                        </SelectGroup>
                                    </SelectContent>
                                </Select>
                            </Field>
                        </CardContent>
                        <CardFooter className="mt-6">
                            <SaveButton processing={processing} />
                        </CardFooter>
                    </>
                )}
            </Form>
        </Card>
    );
}

function GoogleSettings({ google }: { google: Google }) {
    const t = useTranslation();
    const enabled = !!google.clientId && google.hasSecret;
    const configured = !!google.clientId || google.hasSecret || !!google.domain;

    return (
        <Card>
            <CardHeader className="border-b pb-6">
                <div className="flex items-center justify-between gap-2">
                    <CardTitle>{t('settings.google')}</CardTitle>
                    <Badge variant={enabled ? 'default' : 'secondary'}>
                        {enabled ? t('settings.google_enabled') : t('settings.google_disabled')}
                    </Badge>
                </div>
                <CardDescription>{t('settings.google_description')}</CardDescription>
            </CardHeader>
            <Form action="/settings/google" method="put" resetOnSuccess={['client_secret']}>
                {({ errors, processing }) => (
                    <>
                        <CardContent>
                            <FieldGroup>
                                <FieldSet>
                                    <FieldLegend>{t('settings.google_create')}</FieldLegend>
                                    <FieldDescription>{t('settings.google_create_description')}</FieldDescription>
                                    <FieldGroup>
                                        <Field>
                                            <FieldLabel htmlFor="callback_url">{t('settings.callback_url')}</FieldLabel>
                                            <div className="flex gap-2">
                                                <Input
                                                    id="callback_url"
                                                    value={google.callbackUrl}
                                                    readOnly
                                                    className="font-mono"
                                                />
                                                <Button
                                                    variant="outline"
                                                    size="icon"
                                                    aria-label={t('settings.copy')}
                                                    onClick={() => {
                                                        void navigator.clipboard.writeText(google.callbackUrl);
                                                        toast.success(t('settings.copied'));
                                                    }}
                                                >
                                                    <CopyIcon />
                                                </Button>
                                            </div>
                                        </Field>
                                        <div>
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
                                        </div>
                                    </FieldGroup>
                                </FieldSet>

                                <FieldSeparator />

                                <FieldSet>
                                    <FieldLegend>{t('settings.google_credentials')}</FieldLegend>
                                    <FieldDescription>{t('settings.google_credentials_description')}</FieldDescription>
                                    <FieldGroup>
                                        <Field data-invalid={!!errors.client_id}>
                                            <FieldLabel htmlFor="client_id">{t('settings.client_id')}</FieldLabel>
                                            <Input
                                                id="client_id"
                                                name="client_id"
                                                defaultValue={google.clientId ?? ''}
                                                autoComplete="off"
                                                spellCheck={false}
                                                className="font-mono"
                                                aria-invalid={!!errors.client_id}
                                            />
                                            <FieldError>{t.message(errors.client_id)}</FieldError>
                                        </Field>
                                        <Field data-invalid={!!errors.client_secret}>
                                            <FieldLabel htmlFor="client_secret">
                                                {t('settings.client_secret')}
                                            </FieldLabel>
                                            <Input
                                                id="client_secret"
                                                name="client_secret"
                                                type="password"
                                                autoComplete="off"
                                                placeholder={google.hasSecret ? '••••••••••••' : undefined}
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
                                            <FieldLabel htmlFor="domain">
                                                <span>
                                                    {t('settings.domain')}{' '}
                                                    <span className="text-muted-foreground font-normal">
                                                        – {t('common.optional')}
                                                    </span>
                                                </span>
                                            </FieldLabel>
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
                        </CardContent>
                        <CardFooter className="mt-6 gap-3">
                            <SaveButton processing={processing} />
                            {configured && <TurnOffGoogle />}
                        </CardFooter>
                    </>
                )}
            </Form>
        </Card>
    );
}

/** Asks before turning Google sign-in off, since its saved client is erased. */
function TurnOffGoogle() {
    const t = useTranslation();

    return (
        <AlertDialog
            onOpenChange={(open, details) => {
                if (!open && details.returnValue === 'confirm') {
                    router.delete('/settings/google', { preserveScroll: true, preserveState: false });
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
