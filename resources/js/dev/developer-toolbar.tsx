import { WrenchIcon, XIcon } from 'lucide-react';
import { type ReactNode, type RefObject, useCallback, useEffect, useRef, useState } from 'react';

import { Button } from '@/components/ui/button';
import { Failure } from '@/dev/failure';
import { Logs } from '@/dev/logs';
import {
    changeRole,
    eraseSpace,
    expireInvitation,
    expireManagerRequest,
    expireVisit,
    latestLink,
    loadDemoData,
    loadStatus,
    newSignInCode,
    reset,
    setupToken,
    signInAs,
    type Status,
} from '@/dev/requests';
import { useDocumentTranslate } from '@/dev/translate';
import { useVisibility } from '@/dev/visibility';
import { type Role, roleNames } from '@/lib/roles';

export function DeveloperToolbar() {
    const t = useDocumentTranslate();
    const [open, setOpen] = useState(false);
    const button = useRef<HTMLButtonElement>(null);
    const section = useRef<HTMLElement>(null);
    const { visible, hide } = useVisibility(useCallback(() => button.current?.focus(), []));

    if (!visible) return null;

    const close = () => {
        setOpen(false);
        button.current?.focus();
    };

    return (
        <div
            onKeyDown={(event) => {
                if (event.key === 'Escape' && open) close();
            }}
            className="fixed right-3 bottom-3 z-[100] flex flex-col items-end gap-2 text-left text-sm"
        >
            {open && (
                <section
                    ref={section}
                    tabIndex={-1}
                    aria-label={t('Developer toolbar')}
                    className="flex max-h-[calc(100svh-5.5rem)] w-[calc(100vw-1.5rem)] max-w-md flex-col gap-4 overflow-y-auto overscroll-contain rounded-lg border bg-card p-4 wrap-anywhere shadow-lg outline-none"
                >
                    <Panel section={section} onHide={hide} />
                </section>
            )}
            <Button
                ref={button}
                size="icon"
                aria-expanded={open}
                aria-label={t('Developer toolbar')}
                onClick={() => setOpen(!open)}
                className="rounded-full shadow-lg"
            >
                {open ? <XIcon /> : <WrenchIcon />}
            </Button>
        </div>
    );
}

type Erase = 'demo' | 'reset';

interface PanelProps {
    section: RefObject<HTMLElement | null>;
    onHide: () => void;
}

function Panel({ section, onHide }: PanelProps) {
    const t = useDocumentTranslate();
    const [status, setStatus] = useState<Status>();
    const [failure, setFailure] = useState<string>();
    const [token, setToken] = useState<string>();
    const [copied, setCopied] = useState(false);
    const [code, setCode] = useState<string | null>();
    const [emailResult, setEmailResult] = useState<string>();
    const [hourPassed, setHourPassed] = useState(false);
    const [erase, setErase] = useState<Erase>();
    const [showLogs, setShowLogs] = useState(false);
    const [busy, setBusy] = useState(false);

    const attempt = async (action: () => Promise<void>) => {
        setBusy(true);
        setFailure(undefined);
        try {
            await action();
        } catch (error) {
            setFailure(String(error));
        }
        setBusy(false);
    };

    // Rather than disabling the buttons, which would take the focus away from the one just pressed.
    const act = (action: () => Promise<void>) => {
        if (!busy) void attempt(action);
    };

    useEffect(() => {
        const load = () =>
            void attempt(async () => {
                setStatus(await loadStatus());
                setHourPassed(false);
            });
        load();
        // Inertia changes the page without loading the document again.
        document.addEventListener('inertia:navigate', load);

        return () => document.removeEventListener('inertia:navigate', load);
    }, []);

    const showToken = (replace: boolean) =>
        act(async () => {
            setToken(await setupToken(replace));
            setCopied(false);
        });

    // The first button of the logs and of the confirmation takes the focus by itself.
    const isMenu = !erase && !showLogs;
    useEffect(() => {
        if (isMenu) section.current?.focus();
    }, [isMenu, section]);

    if (erase) {
        return (
            <Confirmation
                database={status?.database}
                erase={erase}
                busy={busy}
                failure={failure}
                onCancel={() => setErase(undefined)}
                onConfirm={() =>
                    act(async () => {
                        await (erase === 'demo' ? loadDemoData() : reset());
                        window.location.assign('/');
                    })
                }
            />
        );
    }
    if (showLogs) return <Logs onBack={() => setShowLogs(false)} />;

    const spaces = status?.spaces.filter(({ beingDeleted }) => !beingDeleted) ?? [];
    const deleted = status?.spaces.filter(({ beingDeleted }) => beingDeleted) ?? [];
    const role = status?.role ? t(roleNames[status.role]) : t('None');
    const language = document.documentElement.lang === 'fr' ? t('French') : t('English');

    return (
        <>
            {failure && <Failure message={failure} />}
            {status && (
                <>
                    <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
                        <Fact name={t('Space')}>{status.space ?? t('None')}</Fact>
                        <Fact name={t('User')}>
                            {status.user?.name ?? t('Not signed in')}
                            {status.user?.superadmin && ` (${t('superadmin')})`}
                        </Fact>
                        <Fact name={t('Role')}>{status.visiting ? t('Visitor') : role}</Fact>
                        <Fact name={t('Language')}>{language}</Fact>
                    </dl>

                    {!status.installed && (
                        <Group title={t('Setup')}>
                            <Button variant="outline" onClick={() => showToken(false)}>
                                {t('Get the setup token')}
                            </Button>
                            <Button variant="outline" onClick={() => showToken(true)}>
                                {t('Replace the token')}
                            </Button>
                            {token && (
                                <Button
                                    variant="outline"
                                    onClick={() =>
                                        act(async () => {
                                            await navigator.clipboard.writeText(token);
                                            setCopied(true);
                                        })
                                    }
                                >
                                    {t('Copy')}
                                </Button>
                            )}
                            <div role="status" className="w-full">
                                {token && <code className="select-all">{token}</code>}
                                {copied && <p className="text-muted-foreground">{t('The token was copied.')}</p>}
                            </div>
                        </Group>
                    )}

                    {status.waitsForCode && (
                        <Group title={t('Sign-in code')}>
                            <Button
                                variant="outline"

                                onClick={() => act(async () => setCode(await newSignInCode()))}
                            >
                                {t('Get the sign-in code')}
                            </Button>
                            <p role="status" className="self-center text-base font-semibold">
                                {code === null ? t('No account has this address.') : code}
                            </p>
                        </Group>
                    )}

                    <Group title={t('Sign in as')}>
                        {status.users.length === 0 && <p className="text-muted-foreground">{t('Nobody yet.')}</p>}
                        {status.users.map(({ id, name, email }) => (
                            <Button
                                key={id}
                                variant="outline"

                                title={email}
                                onClick={() =>
                                    act(async () => {
                                        await signInAs(id);
                                        window.location.reload();
                                    })
                                }
                            >
                                {name}
                            </Button>
                        ))}
                    </Group>

                    {status.role && (
                        <Group title={t('Change my role')}>
                            {(Object.keys(roleNames) as Role[]).map((role) => (
                                <Button
                                    key={role}
                                    variant="outline"
                                    aria-pressed={role === status.role}
                                    onClick={() =>
                                        act(async () => {
                                            await changeRole(role);
                                            window.location.reload();
                                        })
                                    }
                                >
                                    {t(roleNames[role])}
                                </Button>
                            ))}
                        </Group>
                    )}

                    {status.visiting && (
                        <Group title={t('Visit')}>
                            <Button
                                variant="outline"
                                onClick={() =>
                                    act(async () => {
                                        await expireVisit();
                                        setHourPassed(true);
                                    })
                                }
                            >
                                {t('Make the hour of the visit pass')}
                            </Button>
                            <p role="status" className="w-full">
                                {hourPassed && t('The hour passed. The next page says that the visit is over.')}
                            </p>
                        </Group>
                    )}

                    <Group title={t('Open a space')}>
                        {spaces.length === 0 && <p className="text-muted-foreground">{t('None')}</p>}
                        {spaces.map(({ name, address, state }) => (
                            <Button key={address} asChild variant="outline">
                                <a href={`/${address}`}>
                                    {name}
                                    {state === 'closed' && ` (${t('Closed').toLowerCase()})`}
                                </a>
                            </Button>
                        ))}
                    </Group>

                    {deleted.length > 0 && (
                        <Group title={t('Being deleted')}>
                            {deleted.map(({ id, name }) => (
                                <Button
                                    key={id}
                                    variant="outline"
                                    onClick={() =>
                                        act(async () => {
                                            await eraseSpace(id);
                                            window.location.reload();
                                        })
                                    }
                                >
                                    {t('Make the 30 days pass: :name', { name })}
                                </Button>
                            ))}
                        </Group>
                    )}
                </>
            )}

            <Group title={t('Emails')}>
                <Button asChild variant="outline">
                    {/* The port where DDEV shows Mailpit. */}
                    <a href={`https://${window.location.hostname}:8026`} target="_blank" rel="noreferrer">
                        Mailpit
                    </a>
                </Button>
                <Button asChild variant="outline">
                    <a href="/_dev/mail">{t('Previews')}</a>
                </Button>
                <Button
                    variant="outline"
                    onClick={() =>
                        act(async () => {
                            const link = await latestLink();
                            setEmailResult(link ? undefined : t('No recent email has a link.'));
                            if (link) window.location.assign(link);
                        })
                    }
                >
                    {t('Open the latest link received')}
                </Button>
                <Button
                    variant="outline"
                    onClick={() =>
                        act(async () => {
                            const email = await expireInvitation();
                            setEmailResult(
                                email ? t('The invitation of :email expired', { email }) : t('No invitation waits.'),
                            );
                        })
                    }
                >
                    {t('Make the latest invitation expire')}
                </Button>
                <Button
                    variant="outline"
                    onClick={() =>
                        act(async () => {
                            const name = await expireManagerRequest();
                            setEmailResult(
                                name
                                    ? t('The 7 days of the request about :name passed.', { name })
                                    : t('No manager has a request to answer.'),
                            );
                        })
                    }
                >
                    {t('Make the 7 days of the latest request about a manager pass')}
                </Button>
                <p role="status" className="w-full">
                    {emailResult}
                </p>
            </Group>

            <Group title={t('Tools')}>
                <Button variant="outline" onClick={() => setShowLogs(true)}>
                    {t('Logs')}
                </Button>
                <Button variant="outline" onClick={() => setErase('demo')}>
                    {t('Demo data')}
                </Button>
                <Button variant="outline" onClick={() => setErase('reset')}>
                    {t('Reset')}
                </Button>
                <Button variant="outline" onClick={onHide}>
                    {t('Hide')}
                </Button>
            </Group>
            <p className="text-muted-foreground">{t('Alt+Shift+D brings the toolbar back, and goes to its button.')}</p>
        </>
    );
}

interface ConfirmationProps {
    database?: string | null;
    erase: Erase;
    busy: boolean;
    failure?: string;
    onCancel: () => void;
    onConfirm: () => void;
}

function Confirmation({ database, erase, busy, failure, onCancel, onConfirm }: ConfirmationProps) {
    const t = useDocumentTranslate();

    return (
        <>
            <h2 className="text-lg font-semibold">{erase === 'demo' ? t('Use the demo data?') : t('Reset Omnia?')}</h2>
            {database && (
                <p>
                    {t('This erases the whole local database, “:name”, and the uploaded files.', { name: database })}{' '}
                    {erase === 'demo' ? t('Then it creates users and two spaces.') : t('Then the setup starts again.')}
                </p>
            )}
            {/* It is undefined while the status loads, or when it couldn't. */}
            {database === null && <p>{t("The database isn't on this computer, so it can't be erased.")}</p>}
            {failure && <Failure message={failure} />}
            <div className="flex flex-wrap justify-end gap-2">
                <Button variant="outline" autoFocus disabled={busy} onClick={onCancel}>
                    {t('Cancel')}
                </Button>
                <Button variant="destructive" aria-disabled={busy} disabled={!database} onClick={onConfirm}>
                    {t('Erase everything')}
                </Button>
            </div>
        </>
    );
}

function Fact({ name, children }: { name: string; children: ReactNode }) {
    return (
        <>
            <dt className="text-muted-foreground">{name}</dt>
            <dd>{children}</dd>
        </>
    );
}

function Group({ title, children }: { title: string; children: ReactNode }) {
    return (
        <div className="flex flex-col gap-1.5">
            <h2 className="font-semibold">{title}</h2>
            <div className="flex flex-wrap gap-2">{children}</div>
        </div>
    );
}
