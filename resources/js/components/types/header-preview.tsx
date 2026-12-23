import { FormDialogBody, FormDialogContent, FormDialogFooter } from '@/components/form-dialog';
import { HeaderText } from '@/components/header-text';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Dialog, DialogClose } from '@/components/ui/dialog';
import { useTranslation } from '@/lib/i18n';
import { type HeaderProperty, renderHeader, type TitleValues, usedProperties } from '@/lib/item-header';
import { cn } from '@/lib/utils';
import type { HeaderTemplate } from '@/types';

type Props = {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    templates: HeaderTemplate[];
    /** The subtitle position: the subtitle shows first when it is above the title. */
    above: boolean;
    properties: HeaderProperty[];
    samples: TitleValues;
    untitledText: string;
    /** The properties Simulate empty empties, kept by the editor so they survive closing the preview. */
    emptied: string[];
    onEmptiedChange: (emptied: string[]) => void;
};

/** A sample item or entity rendered with the templates, over the header editor, and the template it uses. */
export function HeaderPreviewDialog({
    open,
    onOpenChange,
    templates,
    above,
    properties,
    samples,
    untitledText,
    emptied,
    onEmptiedChange,
}: Props) {
    const t = useTranslation();
    const used = new Set(usedProperties(templates));
    const optional = properties.filter((property) => !property.required && used.has(property.key));
    const values = Object.fromEntries(
        Object.entries(samples).map(([key, sample]) => [key, emptied.includes(key) ? '' : sample]),
    );
    const rendered = renderHeader(templates, values);

    return (
        <Dialog open={open} onOpenChange={onOpenChange}>
            <FormDialogContent
                title={t('header.preview')}
                badge={
                    rendered ? (
                        <Badge variant="secondary">{t('header.using_template', { n: rendered.template + 1 })}</Badge>
                    ) : (
                        <Badge variant="outline">{t('header.no_usable_template')}</Badge>
                    )
                }
                description={t('header.preview_description')}
            >
                <FormDialogBody>
                    <div
                        className={cn(
                            'bg-card flex min-w-0 gap-0.5 rounded-lg border px-4 py-3 break-words whitespace-pre-wrap shadow-xs',
                            above ? 'flex-col-reverse' : 'flex-col',
                        )}
                    >
                        {rendered ? (
                            <>
                                <p className="font-semibold">
                                    <HeaderText segments={rendered.title} />
                                </p>
                                {rendered.subtitle.length > 0 && (
                                    <p className="text-muted-foreground text-sm">
                                        <HeaderText segments={rendered.subtitle} />
                                    </p>
                                )}
                            </>
                        ) : (
                            <p className="text-muted-foreground font-semibold italic">{untitledText}</p>
                        )}
                    </div>
                    {optional.length > 0 && (
                        <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
                            <span className="text-muted-foreground text-xs">{t('header.simulate_empty')}</span>
                            {optional.map((property) => (
                                <label key={property.key} className="flex items-center gap-2 text-sm">
                                    <Checkbox
                                        checked={emptied.includes(property.key)}
                                        onCheckedChange={(checked) =>
                                            onEmptiedChange(
                                                checked === true
                                                    ? [...emptied, property.key]
                                                    : emptied.filter((key) => key !== property.key),
                                            )
                                        }
                                    />
                                    {property.label}
                                </label>
                            ))}
                        </div>
                    )}
                </FormDialogBody>
                <FormDialogFooter>
                    <DialogClose render={<Button type="button" variant="outline" />}>{t('common.close')}</DialogClose>
                </FormDialogFooter>
            </FormDialogContent>
        </Dialog>
    );
}
