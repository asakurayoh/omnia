import { Form, Link, usePage } from '@inertiajs/react';
import { type ReactElement, useRef, useState } from 'react';

import { DialogButtons } from '@/components/dialog-buttons';
import { EnterSpace } from '@/components/enter-space';
import { PageHeader } from '@/components/page-header';
import { type RequestToDecide, RequestsToDecide } from '@/components/requests-to-decide';
import { DeleteSpace, RestoreSpace } from '@/components/space-deletion';
import { SpaceFields } from '@/components/space-fields';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogTrigger } from '@/components/ui/dialog';
import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useAddresses } from '@/hooks/use-addresses';
import { type Locale, useTranslate } from '@/i18n';
import { MainLayout } from '@/layouts/main-layout';

interface Props {
    space: {
        name: string;
        address: string;
        language: Locale;
        state: 'open' | 'closed';
        /** The day its data will be erased, when it is being deleted. */
        eraseOn: string | null;
        canRestore: boolean;
        managers: string[];
        /** The one of the first manager, until there is one. */
        invitation: { email: string; expiresAt: string; expired: boolean } | null;
        /** Those about its managers that wait for a superadmin. */
        requests: RequestToDecide[];
        links: { edit: string; closure: string; deletion: string; manager: string; visit: string };
    };
}

export default function Edit({ space }: Props) {
    const t = useTranslate();
    const { adminSpaces } = useAddresses();
    const header = (
        <PageHeader
            eyebrow={space.name}
            title={t('Change a space')}
            action={!space.eraseOn && <EnterSpace name={space.name} visit={space.links.visit} />}
        />
    );

    if (space.eraseOn) {
        return (
            <div className="flex max-w-lg flex-col gap-8">
                {header}
                <RestoreSpace eraseOn={space.eraseOn} canRestore={space.canRestore} deletion={space.links.deletion} />
            </div>
        );
    }

    return (
        <div className="flex max-w-lg flex-col gap-8">
            {header}
            <RequestsToDecide requests={space.requests} />
            <Form action={space.links.edit} method="put">
                {({ errors, processing }) => (
                    <div className="flex flex-col gap-5">
                        <SpaceFields space={space} errors={errors} />
                        <div className="flex flex-wrap gap-2">
                            <Button type="submit" disabled={processing}>
                                {t('Save')}
                            </Button>
                            <Button asChild variant="outline">
                                <Link href={adminSpaces}>{t('Cancel')}</Link>
                            </Button>
                        </div>
                    </div>
                )}
            </Form>
            {space.managers.length === 0 && <FirstManager invitation={space.invitation} action={space.links.manager} />}
            <section className="flex flex-col items-start gap-3 border-t pt-6">
                {space.state === 'open' ? (
                    <Close closure={space.links.closure} />
                ) : (
                    <Reopen closure={space.links.closure} />
                )}
            </section>
            <section className="flex flex-col items-start gap-3 border-t pt-6">
                <DeleteSpace name={space.name} deletion={space.links.deletion} />
            </section>
        </div>
    );
}

Edit.layout = (page: ReactElement) => <MainLayout>{page}</MainLayout>;

function FirstManager({ invitation, action }: { invitation: Props['space']['invitation']; action: string }) {
    const t = useTranslate();
    const { locale } = usePage<{ locale: Locale }>().props;
    const date = new Intl.DateTimeFormat(`${locale}-CA`, { dateStyle: 'medium' });
    // Cancelling removes the button that has the focus.
    const title = useRef<HTMLHeadingElement>(null);
    // As a key, it empties the field once the invitation is sent.
    const [sent, setSent] = useState(0);

    return (
        <section aria-labelledby="first-manager" className="flex flex-col gap-4 border-t pt-6">
            <h2 id="first-manager" ref={title} tabIndex={-1} className="text-lg font-semibold outline-none">
                {t('First manager')}
            </h2>
            {invitation ? (
                <>
                    <p className="wrap-anywhere">
                        {invitation.expired
                            ? t('The invitation of :email expired', { email: invitation.email })
                            : t(':email was invited. The invitation expires on :date.', {
                                  email: invitation.email,
                                  date: date.format(new Date(invitation.expiresAt)),
                              })}
                    </p>
                    <div className="flex flex-wrap gap-2">
                        <Form action={action} method="put" options={{ preserveScroll: true }}>
                            {({ processing }) => (
                                <Button type="submit" variant="outline" disabled={processing}>
                                    {t('Send again')}
                                </Button>
                            )}
                        </Form>
                        <Form
                            action={action}
                            method="delete"
                            options={{ preserveScroll: true }}
                            onSuccess={() => title.current?.focus({ preventScroll: true })}
                        >
                            {({ processing }) => (
                                <Button type="submit" variant="outline" disabled={processing}>
                                    {t('Cancel the invitation')}
                                </Button>
                            )}
                        </Form>
                    </div>
                </>
            ) : (
                <p className="text-muted-foreground">{t('Nobody can invite people to this space yet.')}</p>
            )}
            <Form
                key={sent}
                action={action}
                method="post"
                options={{ preserveScroll: true }}
                onSuccess={() => {
                    setSent((count) => count + 1);
                    title.current?.focus({ preventScroll: true });
                }}
            >
                {({ errors, processing }) => (
                    <div className="flex flex-col gap-4 [&>button]:self-start">
                        <Field
                            label={invitation ? t('Invite someone else instead') : t('Email of the manager')}
                            error={errors.email}
                        >
                            {(control) => <Input {...control} type="email" name="email" autoComplete="off" />}
                        </Field>
                        <Button type="submit" variant="outline" disabled={processing}>
                            {t('Send the invitation')}
                        </Button>
                    </div>
                )}
            </Form>
        </section>
    );
}

function Close({ closure }: { closure: string }) {
    const t = useTranslate();
    const effect = t('Its members will only see that it is closed. It keeps its data, and you can reopen it.');

    return (
        <>
            <h2 className="text-lg font-semibold">{t('Close the space')}</h2>
            <p className="text-muted-foreground">{effect}</p>
            <Dialog>
                <DialogTrigger asChild>
                    <Button variant="outline">{t('Close the space')}</Button>
                </DialogTrigger>
                <DialogContent title={t('Close this space?')} description={effect}>
                    <Form action={closure} method="post">
                        {({ processing }) => (
                            <DialogButtons>
                                <Button type="submit" variant="destructive" disabled={processing}>
                                    {t('Close the space')}
                                </Button>
                            </DialogButtons>
                        )}
                    </Form>
                </DialogContent>
            </Dialog>
        </>
    );
}

function Reopen({ closure }: { closure: string }) {
    const t = useTranslate();

    return (
        <>
            <h2 className="text-lg font-semibold">{t('Reopen the space')}</h2>
            <p className="text-muted-foreground">{t('Its members will find everything as they left it.')}</p>
            <Form action={closure} method="delete">
                {({ processing }) => (
                    <Button type="submit" variant="outline" disabled={processing}>
                        {t('Reopen the space')}
                    </Button>
                )}
            </Form>
        </>
    );
}
