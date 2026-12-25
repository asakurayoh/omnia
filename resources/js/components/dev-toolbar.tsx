import { Link, router, usePage } from '@inertiajs/react';
import { toast } from '@ui-sdk/react/toast';
import {
    CheckIcon,
    CopyIcon,
    DatabaseIcon,
    ExternalLinkIcon,
    EyeOffIcon,
    HistoryIcon,
    InboxIcon,
    KeyRoundIcon,
    LogInIcon,
    type LucideIcon,
    MailIcon,
    RotateCcwIcon,
    ScrollTextIcon,
    SendIcon,
    ShieldCheckIcon,
    ShieldOffIcon,
    WrenchIcon,
} from 'lucide-react';
import { useEffect, useState } from 'react';

import { AboveModals } from '@/components/above-modals';
import { FormDialogBody, FormDialogContent } from '@/components/form-dialog';
import {
    AlertDialog,
    AlertDialogClose,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { Dialog } from '@/components/ui/dialog';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuSeparator,
    DropdownMenuShortcut,
    DropdownMenuSub,
    DropdownMenuSubContent,
    DropdownMenuSubTrigger,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { useRetained } from '@/hooks/use-retained';
import {
    type DevToolbarAction,
    devToolbarShortcut,
    devToolbarVisible,
    isDevToolbarShortcut,
    withDevToolbarChoice,
} from '@/lib/dev-toolbar';
import { type Locale, locales, type Translate, type TranslationKey, translator, useTranslation } from '@/lib/i18n';
import { applyTheme, saveTheme, storedTheme, storeTheme, type Theme, themes } from '@/lib/theme';
import type { DevToolbarUser, SharedProps } from '@/types';

/** What a shortcut flashes for the toolbar to show: a value to copy, or a message. Both are translation keys but the value. */
export type Revealed = { title: string; value?: string; message?: string };

/** The keys that hide or show the button, as this device writes them. */
const shortcut = devToolbarShortcut(typeof navigator === 'undefined' ? '' : navigator.userAgent);

/** Hides or shows the button for the session, staying on the page as it is. */
function choose(action: DevToolbarAction, onSuccess?: () => void) {
    router.visit(withDevToolbarChoice(window.location.href, action), {
        preserveScroll: true,
        preserveState: true,
        replace: true,
        onSuccess,
    });
}

/** Hides the button, then says how to bring it back, with a button that does. */
function hide(t: Translate) {
    choose('hide', () =>
        toast(t('dev_toolbar.hidden'), {
            description: t.rich('dev_toolbar.hidden_description', {
                shortcut: <span className="whitespace-nowrap">{shortcut}</span>,
                parameter: <span className="whitespace-nowrap">?dev_toolbar=show</span>,
            }),
            action: { label: t('dev_toolbar.undo'), onAction: () => choose('show') },
        }),
    );
}

/** The shortcuts that erase something, each confirmed in an alert dialog first. */
const destructiveShortcuts = {
    clearActivityLog: {
        icon: HistoryIcon,
        label: 'dev_toolbar.clear_activity_log',
        title: 'dev_toolbar.clear_activity_log_title',
        description: 'dev_toolbar.clear_activity_log_description',
        run: () => router.delete('/_dev/activity-log', { preserveScroll: true }),
    },
    demoData: {
        icon: DatabaseIcon,
        label: 'dev_toolbar.demo_data',
        title: 'dev_toolbar.demo_data_title',
        description: 'dev_toolbar.demo_data_description',
        run: () => router.post('/_dev/demo-data'),
    },
    reset: {
        icon: RotateCcwIcon,
        label: 'dev_toolbar.reset',
        title: 'dev_toolbar.reset_title',
        description: 'dev_toolbar.reset_description',
        run: () => router.post('/_dev/reset'),
    },
} satisfies Record<
    string,
    { icon: LucideIcon; label: TranslationKey; title: TranslationKey; description: TranslationKey; run: () => void }
>;

/** The dev toolbar, over every page where the server enables it. `DevToolbarLayout` loads it only there. */
export default function DevToolbar({
    devToolbar,
    revealed,
    onClose,
}: {
    devToolbar: NonNullable<SharedProps['devToolbar']>;
    revealed: Revealed | null;
    onClose: () => void;
}) {
    const { locale, auth } = usePage<SharedProps>().props;
    const { url } = usePage();
    const t = useTranslation();
    const [confirming, setConfirming] = useState<keyof typeof destructiveShortcuts | null>(null);
    const shownRevealed = useRetained(revealed);
    const [forcedTheme, setForcedTheme] = useState<Theme>(storedTheme);
    const visible = devToolbarVisible(devToolbar.choice, typeof navigator !== 'undefined' && navigator.webdriver);

    useEffect(() => {
        const onKeyDown = (event: KeyboardEvent) => {
            if (event.repeat || !isDevToolbarShortcut(event)) {
                return;
            }

            event.preventDefault();
            if (visible) {
                hide(translator(locale));
            } else {
                choose('show');
            }
        };

        window.addEventListener('keydown', onKeyDown);

        return () => window.removeEventListener('keydown', onKeyDown);
    }, [visible, locale]);

    const onCodePage = url.startsWith('/login/code') && devToolbar.loginEmail !== null;

    return (
        <>
            {visible && (
                <AboveModals>
                    <DropdownMenu>
                        <DropdownMenuTrigger
                            render={
                                <Button
                                    size="icon"
                                    className="fixed bottom-4 left-4 rounded-full bg-amber-500 text-white shadow-lg hover:bg-amber-600"
                                    aria-label={t('dev_toolbar.open')}
                                />
                            }
                        >
                            <WrenchIcon />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent side="top" align="start" className="w-64">
                            <DropdownMenuLabel>{t('dev_toolbar.title')}</DropdownMenuLabel>
                            <DropdownMenuSeparator />
                            <DropdownMenuGroup>
                                {!devToolbar.installed && (
                                    <DropdownMenuItem onSelect={() => router.post('/_dev/setup-token')}>
                                        <KeyRoundIcon />
                                        {t('dev_toolbar.new_setup_token')}
                                    </DropdownMenuItem>
                                )}
                                {onCodePage && (
                                    <DropdownMenuItem onSelect={() => router.post('/_dev/login-code')}>
                                        <MailIcon />
                                        {t('dev_toolbar.login_code')}
                                    </DropdownMenuItem>
                                )}
                                <SignInAs users={devToolbar.users} />
                                {devToolbar.mailpitUrl && (
                                    <DropdownMenuItem
                                        render={
                                            <a href={devToolbar.mailpitUrl} target="_blank" rel="noopener noreferrer" />
                                        }
                                    >
                                        <SendIcon />
                                        {t('dev_toolbar.sent_emails')}
                                        <ExternalLinkIcon className="ml-auto" />
                                        <span className="sr-only">({t('items.opens_in_new_tab')})</span>
                                    </DropdownMenuItem>
                                )}
                                <DropdownMenuItem render={<Link href="/_dev/mail" />}>
                                    <InboxIcon />
                                    {t('dev_toolbar.email_previews')}
                                </DropdownMenuItem>
                                <DropdownMenuItem render={<Link href="/_dev/logs" />}>
                                    <ScrollTextIcon />
                                    {t('dev_toolbar.logs')}
                                </DropdownMenuItem>
                                {devToolbar.google ? (
                                    <DropdownMenuItem
                                        onSelect={() => router.delete('/_dev/google', { preserveScroll: true })}
                                    >
                                        <ShieldOffIcon />
                                        {t('dev_toolbar.remove_google')}
                                    </DropdownMenuItem>
                                ) : (
                                    <DropdownMenuItem
                                        onSelect={() => router.put('/_dev/google', {}, { preserveScroll: true })}
                                    >
                                        <ShieldCheckIcon />
                                        {t('dev_toolbar.fake_google')}
                                    </DropdownMenuItem>
                                )}
                                <DropdownMenuItem onSelect={() => hide(t)}>
                                    <EyeOffIcon />
                                    {t('dev_toolbar.hide')}
                                    <DropdownMenuShortcut className="hidden pointer-fine:inline">
                                        {shortcut}
                                    </DropdownMenuShortcut>
                                </DropdownMenuItem>
                            </DropdownMenuGroup>
                            <DropdownMenuSeparator />
                            <DropdownMenuLabel>{t('dev_toolbar.language')}</DropdownMenuLabel>
                            <DropdownMenuRadioGroup
                                value={locale}
                                onValueChange={(value) =>
                                    router.put('/_dev/locale', { locale: value }, { preserveScroll: true })
                                }
                            >
                                {(Object.keys(locales) as Locale[]).map((option) => (
                                    <DropdownMenuRadioItem key={option} value={option} lang={option}>
                                        {locales[option]}
                                    </DropdownMenuRadioItem>
                                ))}
                            </DropdownMenuRadioGroup>
                            <DropdownMenuSeparator />
                            <DropdownMenuLabel>{t('theme.label')}</DropdownMenuLabel>
                            {/* Signed in, the profile's theme, as in the avatar menu; signed out, one forced in this
                                browser, to see the public pages in another theme than the device's. */}
                            <DropdownMenuRadioGroup
                                value={auth.user?.theme ?? forcedTheme}
                                onValueChange={(value) => {
                                    if (auth.user) {
                                        saveTheme(value as Theme, '/_dev/theme');
                                    } else {
                                        setForcedTheme(value as Theme);
                                        storeTheme(value as Theme);
                                        applyTheme(null);
                                    }
                                }}
                            >
                                {themes.map(({ theme, label }) => (
                                    <DropdownMenuRadioItem key={theme} value={theme}>
                                        {t(label)}
                                    </DropdownMenuRadioItem>
                                ))}
                            </DropdownMenuRadioGroup>
                            <DropdownMenuSeparator />
                            {(Object.keys(destructiveShortcuts) as (keyof typeof destructiveShortcuts)[]).map(
                                (name) => {
                                    const { icon: Icon, label } = destructiveShortcuts[name];

                                    return (
                                        <DropdownMenuItem key={name} onSelect={() => setConfirming(name)} destructive>
                                            <Icon />
                                            {t(label)}
                                        </DropdownMenuItem>
                                    );
                                },
                            )}
                        </DropdownMenuContent>
                    </DropdownMenu>
                </AboveModals>
            )}

            {/* Outside `AboveModals`: in it, a press on a dialog's backdrop would no longer close the dialog. */}
            <AlertDialog
                open={confirming !== null}
                onOpenChange={(open, details) => {
                    if (!open && details.returnValue === 'confirm' && confirming) {
                        destructiveShortcuts[confirming].run();
                    }
                    if (!open) {
                        setConfirming(null);
                    }
                }}
            >
                {confirming && (
                    <AlertDialogContent>
                        <AlertDialogHeader>
                            <AlertDialogTitle>{t(destructiveShortcuts[confirming].title)}</AlertDialogTitle>
                            <AlertDialogDescription>
                                {t(destructiveShortcuts[confirming].description)}
                            </AlertDialogDescription>
                        </AlertDialogHeader>
                        <AlertDialogFooter>
                            <AlertDialogClose render={<Button type="button" variant="outline" />}>
                                {t('common.cancel')}
                            </AlertDialogClose>
                            <AlertDialogClose render={<Button type="button" variant="destructive" />} value="confirm">
                                {t(destructiveShortcuts[confirming].label)}
                            </AlertDialogClose>
                        </AlertDialogFooter>
                    </AlertDialogContent>
                )}
            </AlertDialog>

            <Dialog open={revealed !== null} onOpenChange={(open) => !open && onClose()}>
                {shownRevealed && (
                    <FormDialogContent
                        title={t.message(shownRevealed.title) ?? shownRevealed.title}
                        description={shownRevealed.message && t.message(shownRevealed.message)}
                    >
                        {shownRevealed.value && (
                            <FormDialogBody>
                                <CopyableValue value={shownRevealed.value} />
                            </FormDialogBody>
                        )}
                    </FormDialogContent>
                )}
            </Dialog>
        </>
    );
}

/** One user: sign in at once. Several: pick one in a submenu. None, or someone signed in already: nothing. */
function SignInAs({ users }: { users: DevToolbarUser[] }) {
    const t = useTranslation();
    const signIn = (user: DevToolbarUser) => router.post('/_dev/sessions', { user: user.id });

    if (users.length === 1) {
        return (
            <DropdownMenuItem onSelect={() => signIn(users[0])}>
                <LogInIcon />
                {t('dev_toolbar.sign_in_as', { name: users[0].name })}
            </DropdownMenuItem>
        );
    }

    if (users.length > 1) {
        return (
            <DropdownMenuSub>
                <DropdownMenuSubTrigger>
                    <LogInIcon className="mr-2 size-4" />
                    {t('dev_toolbar.sign_in')}
                </DropdownMenuSubTrigger>
                <DropdownMenuSubContent className="w-64">
                    {users.map((user) => (
                        <DropdownMenuItem
                            key={user.id}
                            onSelect={() => signIn(user)}
                            className="flex-col items-start gap-0"
                        >
                            <span className="truncate">{user.name}</span>
                            <span className="text-muted-foreground truncate text-xs">{user.email}</span>
                        </DropdownMenuItem>
                    ))}
                </DropdownMenuSubContent>
            </DropdownMenuSub>
        );
    }

    return null;
}

function CopyableValue({ value }: { value: string }) {
    const t = useTranslation();
    const [copied, setCopied] = useState(false);

    const copy = () => {
        void navigator.clipboard.writeText(value).then(() => {
            setCopied(true);
            setTimeout(() => setCopied(false), 1500);
        });
    };

    return (
        <div className="flex items-center gap-2">
            <code className="bg-muted flex-1 rounded-md px-3 py-2 text-center font-mono text-lg tracking-widest select-all">
                {value}
            </code>
            <Button type="button" variant="outline" onClick={copy}>
                {copied ? <CheckIcon /> : <CopyIcon />}
                {copied ? t('dev_toolbar.copied') : t('dev_toolbar.copy')}
            </Button>
        </div>
    );
}
