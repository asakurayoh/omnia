import { ExternalLinkIcon } from 'lucide-react';

import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useTranslation } from '@/lib/i18n';
import { domainOf } from '@/lib/web-address';

/**
 * A link that a user entered, which opens in a new tab: its text, or its domain without one. A text can say anything,
 * so a tooltip, which also describes the link to a screen reader, shows the real domain on hover and on focus. `url`
 * comes from `openableUrl`.
 */
export function WebLink({ url, text }: { url: URL; text?: string }) {
    const t = useTranslation();
    const domain = domainOf(url);
    const hidesDomain = !!text && text !== domain;

    const attributes = {
        href: url.href,
        target: '_blank',
        rel: 'noopener noreferrer',
        className: 'group/link focus-visible:ring-ring/50 relative rounded-sm outline-none focus-visible:ring-[3px]',
    };
    const content = (
        <>
            <span className="group-hover/link:decoration-2 underline underline-offset-4">{text || domain}</span>
            <ExternalLinkIcon aria-hidden className="text-muted-foreground ml-1.5 inline size-3.5 align-[-0.125em]" />
            <span className="sr-only"> ({t('items.opens_in_new_tab')})</span>
        </>
    );

    if (!hidesDomain) return <a {...attributes}>{content}</a>;

    return (
        <Tooltip>
            <TooltipTrigger render={<a {...attributes} />}>{content}</TooltipTrigger>
            <TooltipContent className="max-w-[min(24rem,calc(100vw-2rem))] wrap-anywhere">{domain}</TooltipContent>
        </Tooltip>
    );
}
