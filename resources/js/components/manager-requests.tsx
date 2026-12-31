import { Form, Link, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { Choice } from '@/components/choice';
import { DialogButtons } from '@/components/dialog-buttons';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogTrigger } from '@/components/ui/dialog';
import { Actions, Table } from '@/components/ui/table';
import { type Locale, useTranslate } from '@/i18n';
import { focusContent } from '@/lib/focus';
import { changeNames, type ManagerChange } from '@/lib/manager-changes';

export interface ManagerRequest {
    id: string;
    name: string;
    asker: string;
    change: ManagerChange;
    /** Until when the person can answer. */
    expiresAt: string;
    waitsForSuperadmin: boolean;
    /** Where to cancel it, for the person who asked. */
    cancel: string | null;
    /** The page to answer, for the person it is about. */
    answer: string | null;
}

interface AskProps {
    name: string;
    action: string;
}

/** The button of a manager in the list of members, which asks them to agree. */
export function AskManager({ name, action }: AskProps) {
    const t = useTranslate();
    const [open, setOpen] = useState(false);

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            <DialogTrigger asChild>
                <Button variant="outline" aria-label={t('Ask :name to change', { name })}>
                    {t('Ask for a change')}
                </Button>
            </DialogTrigger>
            <DialogContent
                title={t('Change for :name', { name })}
                description={t(
                    "They must agree. They get an email, and keep their rights meanwhile. If they refuse, or don't answer within 7 days, an administrator of the site decides.",
                )}
            >
                <Form
                    action={action}
                    method="post"
                    options={{ preserveScroll: true }}
                    onSuccess={() => {
                        setOpen(false);
                        focusContent();
                    }}
                >
                    {({ errors, processing }) => (
                        <div className="flex flex-col gap-5">
                            <Choice
                                name="change"
                                label={t('What do you ask for?')}
                                options={(['member', 'reader', 'removal'] as const).map((value) => ({
                                    value,
                                    label: t(changeNames[value]),
                                    help: value === 'removal' ? t('They lose access to the space.') : undefined,
                                }))}
                                error={errors.change}
                            />
                            <DialogButtons>
                                <Button type="submit" disabled={processing}>
                                    {t('Send the request')}
                                </Button>
                            </DialogButtons>
                        </div>
                    )}
                </Form>
            </DialogContent>
        </Dialog>
    );
}

/** The requests that wait, in the page of the members. */
export function ManagerRequests({ requests }: { requests: ManagerRequest[] }) {
    const t = useTranslate();
    const { locale } = usePage<{ locale: Locale }>().props;
    const date = new Intl.DateTimeFormat(`${locale}-CA`, { dateStyle: 'medium', timeStyle: 'short' });

    return (
        <section aria-labelledby="manager-requests" className="flex flex-col gap-4">
            <h2 id="manager-requests" className="text-lg font-semibold">
                {t('Requests about managers')}
            </h2>
            <Table
                label={t('Requests about managers')}
                columns={[t('Name'), t('Request'), t('Asked by'), t('Status'), t('Actions')]}
                rows={requests.map((request) => ({
                    key: request.id,
                    cells: [
                        <span className="font-semibold">{request.name}</span>,
                        t(changeNames[request.change]),
                        request.asker,
                        <span className="max-lg:text-right">
                            {request.waitsForSuperadmin
                                ? t('Waits for an administrator of the site')
                                : t('Waits for their answer until :date', {
                                      date: date.format(new Date(request.expiresAt)),
                                  })}
                        </span>,
                        <Action request={request} />,
                    ],
                }))}
            />
        </section>
    );
}

function Action({ request: { name, waitsForSuperadmin, cancel, answer } }: { request: ManagerRequest }) {
    const t = useTranslate();

    if (answer && !waitsForSuperadmin) {
        return (
            <Actions>
                {/* On a computer, the column can be narrower than the button. */}
                <Button asChild variant="outline" className="max-w-full">
                    <Link href={answer}>{t('Answer')}</Link>
                </Button>
            </Actions>
        );
    }
    if (!cancel) return '—';

    return (
        <Actions>
            <Form action={cancel} method="delete" options={{ preserveScroll: true }} onSuccess={focusContent}>
                {({ processing }) => (
                    <Button
                        type="submit"
                        variant="outline"
                        disabled={processing}
                        aria-label={t('Cancel the request about :name', { name })}
                    >
                        {t('Cancel')}
                    </Button>
                )}
            </Form>
        </Actions>
    );
}
