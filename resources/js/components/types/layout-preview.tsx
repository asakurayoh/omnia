import { FormDialogBody, FormDialogContent, FormDialogFooter } from '@/components/form-dialog';
import { useTypeFamily } from '@/components/types/type-family';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { Dialog, DialogClose } from '@/components/ui/dialog';
import { useFormats } from '@/hooks/use-formats';
import { useTranslation } from '@/lib/i18n';
import type { Layout, LayoutProperty } from '@/lib/item-layout';
import { sampleTitleValues, withCardValues } from '@/lib/sample-values';
import { lowercaseName, nameForm } from '@/lib/text';
import type { Gender, TypeHeader } from '@/types';

type Props = {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    /** The type's names, for the badge and the description. */
    singular: string;
    gender: Gender;
    header: TypeHeader;
    layout: Layout;
    properties: LayoutProperty[];
};

/** An item's or an entity's card with example values, over the Layout step: its header, then the placed properties. */
export function LayoutPreviewDialog({ open, onOpenChange, singular, gender, header, layout, properties }: Props) {
    const t = useTranslation();
    const { card, examples, links } = useTypeFamily();
    const name = lowercaseName(singular.trim());
    const formats = useFormats();
    const titleValues = sampleTitleValues(properties, examples, formats, links?.entityTypes);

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
                            areas: layout.areas,
                            properties,
                            titleValues,
                            values: withCardValues(properties, titleValues, formats, layout.fields, singular.trim()),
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
