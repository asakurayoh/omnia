import { Head, router, usePage } from '@inertiajs/react';
import { BotIcon } from 'lucide-react';
import { useState } from 'react';

import { CopyField } from '@/components/copy-field';
import { DeleteDialog } from '@/components/delete-dialog';
import { EmptyState } from '@/components/empty-state';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field';
import { appLayout } from '@/layouts/page-layouts';
import { dateLocales, type Locale, type Translate, useTranslation } from '@/lib/i18n';

type Assistant = {
    id: string;
    name: string;
    can_write: boolean;
    last_used_at: string;
};

type Props = {
    /** The address of the MCP server. */
    address: string;
    /** Last used first. */
    assistants: Assistant[];
};

export default function Index({ address, assistants }: Props) {
    const t = useTranslation();
    const { locale } = usePage<{ locale: Locale }>().props;
    const [disconnecting, setDisconnecting] = useState<Assistant | null>(null);

    return (
        <>
            <Head title={t('assistants.title')} />
            <div className="flex w-full max-w-prose flex-col gap-6">
                <div className="flex flex-col gap-1">
                    <h1 className="text-2xl font-semibold">{t('assistants.title')}</h1>
                    <p className="text-muted-foreground">{t('assistants.description')}</p>
                </div>
                <Field>
                    <FieldLabel htmlFor="address">{t('assistants.address')}</FieldLabel>
                    <CopyField id="address" value={address} />
                    <FieldDescription>{t('assistants.address_description')}</FieldDescription>
                </Field>
                {assistants.length === 0 ? (
                    <EmptyState
                        icon={BotIcon}
                        title={t('assistants.empty_title')}
                        description={t('assistants.empty_description')}
                    />
                ) : (
                    <ul className="divide-y rounded-xl border">
                        {assistants.map((assistant) => (
                            <li key={assistant.id} className="flex items-center gap-3 p-4">
                                <BotIcon aria-hidden className="text-muted-foreground size-5 shrink-0" />
                                <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                                    <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
                                        <span className="min-w-0 font-medium wrap-anywhere">{assistant.name}</span>
                                        <Badge variant="secondary">
                                            {t(assistant.can_write ? 'assistants.read_write' : 'assistants.read_only')}
                                        </Badge>
                                    </div>
                                    <span className="text-muted-foreground text-sm">
                                        {lastUsed(assistant.last_used_at, locale, t)}
                                    </span>
                                </div>
                                <Button
                                    variant="outline"
                                    aria-label={t('assistants.disconnect_label', { name: assistant.name })}
                                    onClick={() => setDisconnecting(assistant)}
                                >
                                    {t('assistants.disconnect')}
                                </Button>
                            </li>
                        ))}
                    </ul>
                )}
            </div>
            <DeleteDialog
                target={disconnecting}
                title={({ name }) => t('assistants.disconnect_title', { name })}
                description={({ name }) => t('assistants.disconnect_description', { name })}
                confirmLabel={t('assistants.disconnect')}
                onOpenChange={(open) => !open && setDisconnecting(null)}
                onConfirm={({ id }) => router.delete(`/assistants/${id}`, { preserveScroll: true })}
            />
        </>
    );
}

Index.layout = appLayout;

function lastUsed(at: string, locale: Locale, t: Translate): string {
    const date = new Date(at);
    if (date.toDateString() === new Date().toDateString()) {
        const time = new Intl.DateTimeFormat(dateLocales[locale], { timeStyle: 'short' });

        return t('assistants.last_used_today', { time: time.format(date) });
    }
    const day = new Intl.DateTimeFormat(dateLocales[locale], { dateStyle: 'long' });

    return t('assistants.last_used_on', { date: day.format(date) });
}
