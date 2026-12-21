import { FormDialogBody, FormDialogContent, FormDialogFooter } from '@/components/form-dialog';
import { ItemCardContent } from '@/components/items/item-card';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { Dialog, DialogClose } from '@/components/ui/dialog';
import { useTranslation } from '@/lib/i18n';
import type { LayoutProperty } from '@/lib/item-layout';
import { sampleValues } from '@/lib/sample-values';
import { lowercaseName, nameForm } from '@/lib/text';
import type { Gender, ItemHeader, ItemLayout } from '@/types';

type Props = {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    /** The item type's names, for the badge and the description. */
    singular: string;
    gender: Gender;
    header: ItemHeader;
    layout: ItemLayout;
    properties: LayoutProperty[];
};

/** An item's card with example values, over the Layout step: its header, then the properties the layout places. */
export function LayoutPreviewDialog({ open, onOpenChange, singular, gender, header, layout, properties }: Props) {
    const t = useTranslation();
    const name = lowercaseName(singular.trim());

    return (
        <Dialog open={open} onOpenChange={onOpenChange}>
            <FormDialogContent
                title={t('layout.preview')}
                description={t(`layout.preview_description_${nameForm(name, gender, t.locale)}`, { name })}
            >
                <FormDialogBody>
                    <Card className="gap-0 py-0">
                        <ItemCardContent
                            singular={singular}
                            header={header}
                            layout={layout}
                            labels={new Map(properties.map(({ key, label }) => [key, label]))}
                            values={sampleValues(properties)}
                        />
                    </Card>
                </FormDialogBody>
                <FormDialogFooter>
                    <DialogClose render={<Button type="button" variant="outline" />}>{t('common.close')}</DialogClose>
                </FormDialogFooter>
            </FormDialogContent>
        </Dialog>
    );
}
