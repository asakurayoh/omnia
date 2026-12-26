import { createContext, useContext } from 'react';

import {
    RecordCombobox,
    type RecordComboboxProps,
    type RecordOption,
    useRecordSearch,
} from '@/components/items/record-combobox';
import { useLinkedEntities } from '@/hooks/use-entity-links';
import { fetchJson } from '@/lib/fetch-json';
import { useTranslation } from '@/lib/i18n';
import { linkedItemName, propertyOf, showsItemTypes } from '@/lib/item-links';
import type { LinkedItem, Property } from '@/types';

/** The id of the item that the form edits, which never links to itself. */
export const EditedItemContext = createContext<string | undefined>(undefined);

type Option = RecordOption & { item: LinkedItem };

/** A search among the user's own items that a property links to, by title, to choose one. */
export function ItemCombobox({
    property,
    ...props
}: RecordComboboxProps & { property: Pick<Property, 'id' | 'linked_item_types'> }) {
    const t = useTranslation();
    const links = useLinkedEntities();
    const edited = useContext(EditedItemContext);
    const search = useRecordSearch();
    const { value, use = 'field' } = props;
    const except = [...(props.except ?? []), ...(edited ? [edited] : [])];
    const typeOf = (item: LinkedItem | undefined) =>
        item && showsItemTypes(property) ? `· ${item.singular}` : undefined;

    const load = async (text: string, signal: AbortSignal): Promise<Option[]> => {
        const query = new URLSearchParams([
            ['property', propertyOf(property.id)],
            ['search', text],
            ...except.map((id) => ['except[]', id]),
        ]);
        const items = await fetchJson<(LinkedItem & { id: string })[]>(`/items/options?${query}`, signal);

        return items.map(({ id, ...item }) => ({
            id,
            item,
            name: linkedItemName(item, t),
            detail: showsItemTypes(property) && (
                <span className="text-muted-foreground text-[0.85em]"> {typeOf(item)}</span>
            ),
        }));
    };

    return (
        <RecordCombobox<Option>
            {...props}
            except={except}
            load={load}
            nameOf={(id) => linkedItemName(links.itemOf(id), t)}
            detail={value ? typeOf(links.itemOf(value)) : undefined}
            placeholder={use === 'add' ? `${t('item_links.add')}…` : t('entities.search')}
            onChoose={({ id, item }) => links.rememberItem(id, item)}
            search={search}
        />
    );
}
