import { Head, Link, router } from '@inertiajs/react';
import type { MouseEvent } from 'react';

import {
    Breadcrumb,
    BreadcrumbItem,
    BreadcrumbLink,
    BreadcrumbList,
    BreadcrumbPage,
    BreadcrumbSeparator,
} from '@/components/ui/breadcrumb';
import { helpLayout } from '@/layouts/page-layouts';
import { useTranslation } from '@/lib/i18n';
import type { HelpSection } from '@/types';

type Props = {
    section: HelpSection;
    title: string;
    /** Rendered from `docs/help/` when the application was compiled, so it is trusted. */
    html: string;
};

/** Links between help pages go through Inertia like any other, instead of reloading the whole application. */
function visitHelpLinks(event: MouseEvent<HTMLElement>) {
    const link = (event.target as HTMLElement).closest('a');
    const href = link?.getAttribute('href');
    if (!href?.startsWith('/') || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey) {
        return;
    }
    event.preventDefault();
    router.visit(href);
}

export default function Show({ section, title, html }: Props) {
    const t = useTranslation();

    return (
        <>
            <Head title={title} />
            <div className="flex w-full max-w-prose flex-col gap-6">
                <Breadcrumb>
                    <BreadcrumbList>
                        <BreadcrumbItem>
                            <BreadcrumbLink render={<Link href="/help" />}>{t('help.title')}</BreadcrumbLink>
                        </BreadcrumbItem>
                        <BreadcrumbSeparator />
                        <BreadcrumbItem>
                            <BreadcrumbPage>{t(`help.sections.${section}`)}</BreadcrumbPage>
                        </BreadcrumbItem>
                    </BreadcrumbList>
                </Breadcrumb>
                <article
                    className="prose prose-neutral dark:prose-invert max-md:prose-code:wrap-anywhere"
                    onClick={visitHelpLinks}
                >
                    <h1>{title}</h1>
                    <div dangerouslySetInnerHTML={{ __html: html }} />
                </article>
            </div>
        </>
    );
}

Show.layout = helpLayout;
