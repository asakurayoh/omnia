import { ChevronRightIcon } from 'lucide-react';

import { FormDialogContent } from '@/components/form-dialog';
import { ItemTypeInitial } from '@/components/item-types/item-type-list';
import { Button } from '@/components/ui/button';
import { Dialog, DialogClose } from '@/components/ui/dialog';
import { useTranslation } from '@/lib/i18n';
import type { ItemType } from '@/types';

/** With several item types, adding an item starts by choosing its type, in the administrator's order. */
export function ItemTypePicker({
    open,
    itemTypes,
    onOpenChange,
    onPick,
}: {
    open: boolean;
    itemTypes: ItemType[];
    onOpenChange: (open: boolean) => void;
    onPick: (itemType: ItemType) => void;
}) {
    const t = useTranslation();

    return (
        <Dialog open={open} onOpenChange={onOpenChange}>
            <FormDialogContent narrow title={t('items.add')} description={t('items.choose_type')}>
                <ul className="flex min-h-0 flex-col gap-1 overflow-y-auto p-3">
                    {itemTypes.map((itemType) => (
                        <li key={itemType.id}>
                            <button
                                type="button"
                                onClick={() => onPick(itemType)}
                                className="hover:bg-accent focus-visible:ring-ring/50 flex w-full items-center gap-3 rounded-md px-3 py-2.5 text-left text-sm font-medium transition-colors outline-none focus-visible:ring-[3px]"
                            >
                                <ItemTypeInitial itemType={itemType} className="size-9 rounded-lg" />
                                <span className="min-w-0 flex-1 break-words">{itemType.singular}</span>
                                <ChevronRightIcon className="text-muted-foreground size-4" />
                            </button>
                        </li>
                    ))}
                </ul>
                <div className="flex flex-col gap-2 px-6 pb-6 *:w-full sm:flex-row sm:items-center sm:*:w-auto">
                    <DialogClose render={<Button type="button" variant="outline" />}>{t('common.cancel')}</DialogClose>
                </div>
            </FormDialogContent>
        </Dialog>
    );
}
