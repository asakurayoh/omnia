import { Head, Link } from '@inertiajs/react';
import { ChevronRightIcon } from 'lucide-react';

import { Card } from '@/components/ui/card';
import { helpLayout } from '@/layouts/page-layouts';
import { useTranslation } from '@/lib/i18n';
import type { HelpSection } from '@/types';

type Props = {
    /** Only the sections with pages the user may read, in their order. */
    sections: { key: HelpSection; pages: { slug: string; title: string }[] }[];
};

export default function Index({ sections }: Props) {
    const t = useTranslation();

    return (
        <>
            <Head title={t('help.title')} />
            <div className="flex w-full max-w-prose flex-col gap-6">
                <div className="flex flex-col gap-1">
                    <h1 className="text-2xl font-semibold">{t('help.title')}</h1>
                    <p className="text-muted-foreground">{t('help.description')}</p>
                </div>
                {sections.map((section) => (
                    <section key={section.key} className="flex flex-col gap-3">
                        <h2 className="text-lg font-semibold">{t(`help.sections.${section.key}`)}</h2>
                        <Card className="gap-0 py-0">
                            <ul className="divide-y">
                                {section.pages.map((page) => (
                                    <li key={page.slug}>
                                        <Link
                                            href={`/help/${page.slug}`}
                                            className="hover:bg-muted/50 flex items-center justify-between px-6 py-3"
                                        >
                                            {page.title}
                                            <ChevronRightIcon className="text-muted-foreground size-4" />
                                        </Link>
                                    </li>
                                ))}
                            </ul>
                        </Card>
                    </section>
                ))}
            </div>
        </>
    );
}

Index.layout = helpLayout;
