import { Form, usePage } from '@inertiajs/react';
import { type ReactElement, type ReactNode, useId, useState } from 'react';
import { toast } from 'sonner';

import { PageHeader } from '@/components/page-header';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useAddresses } from '@/hooks/use-addresses';
import { type Locale, useTranslate } from '@/i18n';
import { MainLayout } from '@/layouts/main-layout';

interface Device {
    name: string | null;
    last_activity: string;
    current: boolean;
}

interface Props {
    profile: { name: string; email: string };
    /** The new address that waits for a confirmation. */
    pending_email: string | null;
    devices: Device[];
}

export default function Show({ profile, pending_email: pendingEmail, devices }: Props) {
    const t = useTranslate();
    const addresses = useAddresses();

    return (
        <div className="flex flex-col gap-8">
            <PageHeader title={t('My profile')} />

            <Section title={t('Name')}>
                <Form
                    action={addresses.profile}
                    method="put"
                    options={{ preserveScroll: true }}
                    onSuccess={() => toast(t('Your name was saved.'))}
                >
                    {({ errors, processing }) => (
                        <div className="flex flex-col gap-4 [&>button]:self-start">
                            <Field label={t('Your name')} error={errors.name}>
                                {(control) => (
                                    <Input {...control} name="name" defaultValue={profile.name} autoComplete="name" />
                                )}
                            </Field>
                            <Button type="submit" disabled={processing}>
                                {t('Save')}
                            </Button>
                        </div>
                    )}
                </Form>
            </Section>

            <Section title={t('Email')}>
                <Email current={profile.email} pending={pendingEmail} />
            </Section>

            <Section title={t('Devices')}>
                <ul className="flex flex-col divide-y rounded-md border bg-card">
                    {devices.map((device, index) => (
                        <DeviceRow key={index} device={device} />
                    ))}
                </ul>
                <p className="text-sm text-muted-foreground">
                    {t(
                        'This list shows recent activity. A device where you stay signed in can be missing, but the button signs it out too.',
                    )}
                </p>
                <Form
                    action={addresses.otherSessions}
                    method="delete"
                    options={{ preserveScroll: true }}
                    onSuccess={() => toast(t('Your other devices are signed out.'))}
                >
                    {({ processing }) => (
                        <Button type="submit" variant="outline" disabled={processing}>
                            {t('Sign out of the other devices')}
                        </Button>
                    )}
                </Form>
            </Section>
        </div>
    );
}

Show.layout = (page: ReactElement) => <MainLayout>{page}</MainLayout>;

function Section({ title, children }: { title: string; children: ReactNode }) {
    const id = useId();

    return (
        <section aria-labelledby={id} className="flex max-w-lg flex-col gap-4">
            <h2 id={id} className="text-lg font-semibold">
                {title}
            </h2>
            {children}
        </section>
    );
}

function Email({ current, pending }: { current: string; pending: string | null }) {
    const t = useTranslate();
    const { profileEmail } = useAddresses();
    // How many changes were asked for. As a key, it empties the field.
    const [asked, setAsked] = useState(0);

    return (
        <>
            <p className="wrap-anywhere">{t('Current address: :email', { email: current })}</p>

            <div role="status" className="empty:hidden">
                {pending && (
                    <p className="wrap-anywhere">
                        {t(
                            'Open the link sent to :email within 24 hours. Until then, you sign in with your current address.',
                            { email: pending },
                        )}
                    </p>
                )}
            </div>
            {pending && (
                <Form
                    action={profileEmail}
                    method="delete"
                    options={{ preserveScroll: true }}
                    onSuccess={() => toast(t('The change was cancelled.'))}
                >
                    {({ processing }) => (
                        <Button type="submit" variant="outline" disabled={processing}>
                            {t('Cancel the change')}
                        </Button>
                    )}
                </Form>
            )}

            <Form
                key={asked}
                action={profileEmail}
                method="post"
                options={{ preserveScroll: true }}
                onSuccess={() => setAsked((count) => count + 1)}
            >
                {({ errors, processing }) => (
                    <div className="flex flex-col gap-4 [&>button]:self-start">
                        <Field label={t('New address')} error={errors.email}>
                            {(control) => <Input {...control} type="email" name="email" autoComplete="email" />}
                        </Field>
                        <Button type="submit" disabled={processing}>
                            {t('Change my address')}
                        </Button>
                    </div>
                )}
            </Form>
        </>
    );
}

function DeviceRow({ device: { name, last_activity: lastActivity, current } }: { device: Device }) {
    const t = useTranslate();
    const { locale } = usePage<{ locale: Locale }>().props;
    const date = new Intl.DateTimeFormat(`${locale}-CA`, { dateStyle: 'medium', timeStyle: 'short' });

    return (
        <li className="flex flex-wrap items-center justify-between gap-x-4 gap-y-1 px-4 py-3">
            <span className="font-semibold">{name ?? t('Unknown device')}</span>
            {current ? (
                <Badge>{t('This device')}</Badge>
            ) : (
                <span className="text-sm text-muted-foreground">
                    {t('Last activity: :date', { date: date.format(new Date(lastActivity)) })}
                </span>
            )}
        </li>
    );
}
