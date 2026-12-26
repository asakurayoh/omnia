import { PlusIcon } from 'lucide-react';
import { useState } from 'react';

import { addText } from '@/components/items/item-title';
import { ItemTypePicker } from '@/components/items/item-type-picker';
import { Button } from '@/components/ui/button';
import { ValuesDialog, type ValuesDialogTarget } from '@/components/values-dialog';
import { EntityLinksContext, type EntityLinks } from '@/hooks/use-entity-links';
import { useTranslation } from '@/lib/i18n';
import type { ItemType } from '@/types';

/** The button that adds an item: of the type that the page shows, or of the one chosen first when there are several. */
export function AddItemButton({
    itemTypes,
    shownType,
    onAdd,
}: {
    itemTypes: ItemType[];
    shownType: ItemType | undefined;
    onAdd: (itemType: ItemType) => void;
}) {
    const t = useTranslation();
    const [choosing, setChoosing] = useState(false);
    // On the page of a type, or with a single type, there is nothing to choose.
    const typeToAdd = shownType ?? (itemTypes.length === 1 ? itemTypes[0] : undefined);

    return (
        <>
            <Button
                onClick={() => (typeToAdd ? onAdd(typeToAdd) : setChoosing(true))}
                // The long name of a type wraps rather than widens the page.
                className="h-auto min-h-9 max-w-full whitespace-normal"
            >
                <PlusIcon />
                {shownType ? addText(shownType, t) : t('items.add')}
            </Button>
            <ItemTypePicker
                open={choosing}
                itemTypes={itemTypes}
                onOpenChange={setChoosing}
                onPick={(itemType) => {
                    setChoosing(false);
                    onAdd(itemType);
                }}
            />
        </>
    );
}

/** The form of an item, on a page: open while there is a target. */
export function ItemDialog({
    links,
    target,
    onChange,
}: {
    links: EntityLinks;
    target: ValuesDialogTarget | null;
    onChange: (target: ValuesDialogTarget | null) => void;
}) {
    return (
        <EntityLinksContext value={links}>
            <ValuesDialog
                family="items"
                target={target}
                onOpenChange={(open) => !open && onChange(null)}
                onSaved={() => onChange(null)}
                onAddNext={onChange}
            />
        </EntityLinksContext>
    );
}
