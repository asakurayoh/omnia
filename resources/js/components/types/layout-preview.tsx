import { FormDialogBody, FormDialogContent, FormDialogFooter } from '@/components/form-dialog';
import { useTypeFamily } from '@/components/types/type-family';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { Dialog, DialogClose } from '@/components/ui/dialog';
import { useTranslation } from '@/lib/i18n';
import type { Areas, LayoutProperty } from '@/lib/item-layout';
import { sampleValues, withEntityValues, withLinkValues } from '@/lib/sample-values';
import { lowercaseName, nameForm } from '@/lib/text';
import type { Gender, TypeHeader } from '@/types';

type Props = {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    /** The type's names, for the badge and the description. */
    singular: string;
    gender: Gender;
    header: TypeHeader;
    layout: Areas;
    properties: LayoutProperty[];
};

/** An item's or an entity's card with example values, over the Layout step: its header, then the placed properties. */
export function LayoutPreviewDialog({ open, onOpenChange, singular, gender, header, layout, properties }: Props) {
    const t = useTranslation();
    const { card, examples, links } = useTypeFamily();
    const name = lowercaseName(singular.trim());
    const samples = sampleValues(properties, examples);

    return (
        <Dialog open={open} onOpenChange={onOpenChange}>
            <FormDialogContent
                title={t('layout.preview')}
                description={t(`layout.preview_description_${nameForm(name, gender, t.locale)}`, { name })}
            >
                <FormDialogBody>
                    <Card className="gap-0 py-0">
                        {card({
                            singular,
                            header,
                            layout,
                            properties,
                            titleValues: withEntityValues(properties, samples, links?.entityTypes),
                            values: withLinkValues(properties, samples),
                        })}
                    </Card>
                </FormDialogBody>
                <FormDialogFooter>
                    <DialogClose render={<Button type="button" variant="outline" />}>{t('common.close')}</DialogClose>
                </FormDialogFooter>
            </FormDialogContent>
        </Dialog>
    );
}
