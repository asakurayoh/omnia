import { Form } from '@inertiajs/react';
import { useState } from 'react';

import { DialogButtons } from '@/components/dialog-buttons';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogTrigger } from '@/components/ui/dialog';
import { useTranslate } from '@/i18n';
import { focusContent } from '@/lib/focus';
import { changeNames, type ManagerChange } from '@/lib/manager-changes';

export interface RequestToDecide {
    id: string;
    name: string;
    asker: string;
    change: ManagerChange;
    /** Otherwise, the 7 days passed without an answer. */
    refused: boolean;
    decision: string;
}

/** The requests about managers that only a superadmin can still answer. */
export function RequestsToDecide({ requests }: { requests: RequestToDecide[] }) {
    const t = useTranslate();

    if (requests.length === 0) return null;

    return (
        <section aria-labelledby="requests-to-decide" className="flex flex-col gap-4">
            <h2 id="requests-to-decide" className="text-lg font-semibold">
                {t('Requests to decide')}
            </h2>
            <ul className="flex flex-col gap-4">
                {requests.map((request) => (
                    <li key={request.id} className="rounded-md border bg-card p-4 wrap-anywhere">
                        <Request request={request} />
                    </li>
                ))}
            </ul>
        </section>
    );
}

function Request({ request: { name, asker, change, refused, decision } }: { request: RequestToDecide }) {
    const t = useTranslate();
    const [accepting, setAccepting] = useState(false);
    const asked = t('Request of :asker: :change', { asker, change: t(changeNames[change]) });

    return (
        <div className="flex flex-col gap-3">
            <div>
                <h3 className="font-semibold">{name}</h3>
                <p>{asked}</p>
                <p className="text-muted-foreground">
                    {refused ? t(':name refused.', { name }) : t(":name didn't answer within 7 days.", { name })}
                </p>
            </div>
            <div className="flex flex-wrap gap-2">
                <Dialog open={accepting} onOpenChange={setAccepting}>
                    <DialogTrigger asChild>
                        <Button variant="outline" aria-label={t('Accept the request about :name', { name })}>
                            {t('Accept the request')}
                        </Button>
                    </DialogTrigger>
                    <DialogContent
                        title={t('Accept the request about :name?', { name })}
                        description={`${asked}. ${t('The change is made at once, without their agreement.')}`}
                    >
                        <Form
                            action={decision}
                            method="post"
                            options={{ preserveScroll: true }}
                            onSuccess={() => {
                                setAccepting(false);
                                focusContent();
                            }}
                        >
                            {({ processing }) => (
                                <DialogButtons>
                                    <Button type="submit" variant="destructive" disabled={processing}>
                                        {t('Accept the request')}
                                    </Button>
                                </DialogButtons>
                            )}
                        </Form>
                    </DialogContent>
                </Dialog>
                <Form action={decision} method="delete" options={{ preserveScroll: true }} onSuccess={focusContent}>
                    {({ processing }) => (
                        <Button
                            type="submit"
                            variant="outline"
                            disabled={processing}
                            aria-label={t('Refuse the request about :name', { name })}
                        >
                            {t('Refuse the request')}
                        </Button>
                    )}
                </Form>
            </div>
        </div>
    );
}
