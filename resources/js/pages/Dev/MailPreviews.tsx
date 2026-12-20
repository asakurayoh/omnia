import { Head, Link, router, usePage } from '@inertiajs/react';
import { ArrowLeftIcon, MonitorIcon, SmartphoneIcon } from 'lucide-react';
import { useState } from 'react';

import { LanguageToggle } from '@/components/language-toggle';
import { SegmentedControl, SegmentedControlItem } from '@/components/ui/segmented-control';
import { type Locale, useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { SharedProps } from '@/types';

type Format = 'html' | 'text';

type Device = 'desktop' | 'mobile';

type Props = {
    /** Every email, with its subject in `locale`. The id is the name of its view. */
    emails: { id: string; subject: string }[];
    locale: Locale;
    format: Format;
};

export default function MailPreviews({ emails, locale, format }: Props) {
    const { url, props } = usePage<SharedProps>();
    const { appName } = props;
    const t = useTranslation();
    const [device, setDevice] = useState<Device>('desktop');

    const asked = new URLSearchParams(url.split('?')[1]).get('mail');
    const selected = emails.find((email) => email.id === asked) ?? emails[0];

    const show = (changes: { mail?: string; locale?: Locale; format?: Format }) =>
        router.get(
            '/_dev/mail',
            { mail: selected?.id, locale, format, ...changes },
            { preserveState: true, preserveScroll: true, replace: true },
        );

    return (
        <div className="flex min-h-svh flex-col md:h-svh md:flex-row">
            <Head title={t('mail_previews.title')} />

            <aside className="flex flex-col border-b md:w-72 md:shrink-0 md:border-r md:border-b-0">
                <div className="flex flex-col gap-1 border-b p-4">
                    <Link
                        href="/"
                        className="flex items-center gap-1 text-sm text-muted-foreground hover:text-foreground"
                    >
                        <ArrowLeftIcon className="size-4" />
                        {appName}
                    </Link>
                    <h1 className="text-xl font-semibold">{t('mail_previews.title')}</h1>
                </div>
                {/* Room at the bottom for the dev toolbar's button, which floats over this corner. */}
                <nav className="flex flex-col gap-1 p-2 md:min-h-0 md:flex-1 md:overflow-y-auto md:pb-16">
                    {emails.map((email) => (
                        <button
                            key={email.id}
                            type="button"
                            onClick={() => show({ mail: email.id })}
                            aria-current={email.id === selected?.id ? 'true' : undefined}
                            className={cn(
                                'flex flex-col gap-0.5 rounded-md px-3 py-2 text-left transition-colors hover:bg-accent/50',
                                email.id === selected?.id && 'bg-accent text-accent-foreground hover:bg-accent',
                            )}
                        >
                            <span className="text-sm font-medium">{email.subject}</span>
                            <span className="font-mono text-xs text-muted-foreground">{email.id}</span>
                        </button>
                    ))}
                </nav>
            </aside>

            {selected && (
                <main className="flex min-w-0 flex-1 flex-col gap-3 p-4 md:min-h-0">
                    <div className="flex flex-wrap items-center gap-2">
                        <LanguageToggle
                            value={locale}
                            onValueChange={(value) => show({ locale: value })}
                            aria-label={t('mail_previews.language')}
                        />
                        <SegmentedControl<Format>
                            value={format}
                            onValueChange={(value) => show({ format: value as Format })}
                            aria-label={t('mail_previews.format')}
                        >
                            <SegmentedControlItem value="html">{t('mail_previews.html')}</SegmentedControlItem>
                            <SegmentedControlItem value="text">{t('mail_previews.text')}</SegmentedControlItem>
                        </SegmentedControl>
                        <SegmentedControl<Device>
                            value={device}
                            onValueChange={(value) => setDevice(value as Device)}
                            aria-label={t('mail_previews.device')}
                        >
                            <SegmentedControlItem value="desktop" aria-label={t('mail_previews.desktop')}>
                                <MonitorIcon />
                            </SegmentedControlItem>
                            <SegmentedControlItem value="mobile" aria-label={t('mail_previews.mobile')}>
                                <SmartphoneIcon />
                            </SegmentedControlItem>
                        </SegmentedControl>
                    </div>

                    <p className="text-sm">
                        <span className="text-muted-foreground">{t('mail_previews.subject')}</span>{' '}
                        <span className="font-medium">{selected.subject}</span>
                    </p>

                    {/* White like a mail client, even in dark mode. */}
                    <iframe
                        key={`${selected.id}-${locale}-${format}`}
                        title={selected.subject}
                        src={`/_dev/mail/${selected.id}?locale=${locale}&format=${format}`}
                        sandbox=""
                        className={cn(
                            'h-[70vh] rounded-md border bg-white md:h-auto md:min-h-0 md:flex-1',
                            device === 'mobile' ? 'mx-auto w-[375px] max-w-full' : 'w-full',
                        )}
                    />
                </main>
            )}
        </div>
    );
}
