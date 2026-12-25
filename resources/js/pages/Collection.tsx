import { Head, Link, router, usePage } from '@inertiajs/react';
import { toast } from '@ui-sdk/react/toast';
import { LibraryIcon, PlusIcon, ShapesIcon } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';

import { HistoryDialog, type HistoryTarget } from '@/components/activity-log/history-dialog';
import { DeleteDialog } from '@/components/delete-dialog';
import { EmptyState } from '@/components/empty-state';
import { EntityHrefContext } from '@/components/entities/entity-link';
import { PropertyFilteredList } from '@/components/filters/property-filtered-list';
import { BulkEditDialog } from '@/components/items/bulk-edit-dialog';
import { EntityFilter, NoItemOfEntity } from '@/components/items/entity-filter';
import { ItemCard } from '@/components/items/item-card';
import { addText, countForm, countText, emptyTitle, itemTitle, toastItem } from '@/components/items/item-title';
import { ItemTypePicker } from '@/components/items/item-type-picker';
import { SelectionBar, SelectionBox } from '@/components/items/selection-panel';
import { Pagination } from '@/components/pagination';
import { Button } from '@/components/ui/button';
import { ValuesDialog, type ValuesDialogTarget } from '@/components/values-dialog';
import { rememberDeleted, useDeletedItems } from '@/hooks/use-deleted-items';
import { EntityLinksContext, useEntityLinks } from '@/hooks/use-entity-links';
import { useItemSelection } from '@/hooks/use-item-selection';
import { appLayout } from '@/layouts/page-layouts';
import type { LinkedEntities } from '@/lib/entity-links';
import { useTranslation } from '@/lib/i18n';
import { savedImage } from '@/lib/images';
import { type EntityRef, untitled } from '@/lib/item-header';
import { commonProperties, type SelectedItem } from '@/lib/item-selection';
import { entityListHref } from '@/lib/property-filters';
import type {
    AppliedFilters,
    Entity,
    EntityType,
    Item,
    ItemType,
    ListSort,
    ListViews,
    Paginator,
    SharedProps,
    StoredLink,
} from '@/types';

type DeleteTarget = { item: Item; itemType: ItemType };

type Props = {
    /** The type whose items the page shows, or `null` for every item. */
    itemTypeId: string | null;
    /** The entity whose items the page shows, or `null` for every item. */
    entity: Entity | null;
    /** Every item type, in the administrator's order, with its properties and header. */
    itemTypes: ItemType[];
    /** Every entity type, with its properties and header. */
    entityTypes: EntityType[];
    /** A page of the user's items, in the order of `sort`. */
    items: Paginator<Item>;
    /** The entities of `items`, and `entity`, by id. */
    linkedEntities: LinkedEntities;
    /** Those that `items` match, on the page of a type. */
    filters: AppliedFilters;
    sort: ListSort;
    /** The user's views of the list. */
    views: ListViews;
};

export default function Collection({
    itemTypeId,
    entity,
    itemTypes,
    entityTypes,
    items,
    linkedEntities,
    filters,
    sort,
    views,
}: Props) {
    const t = useTranslation();
    const links = useEntityLinks(entityTypes, linkedEntities);
    const titleValuesOf = (item: Item, itemType: ItemType) => links.named(itemType.properties, item.values);
    const nameOf = (item: Item, itemType: ItemType) => itemTitle(itemType, titleValuesOf(item, itemType), t);
    const { auth } = usePage<SharedProps>().props;
    const canManageItemTypes = auth.user?.permissions.includes('manage item types') ?? false;
    const types = new Map(itemTypes.map((itemType) => [itemType.id, itemType]));
    const [choosing, setChoosing] = useState(false);
    const [editing, setEditing] = useState<ValuesDialogTarget | null>(null);
    const [deleting, setDeleting] = useState<DeleteTarget | null>(null);
    const [history, setHistory] = useState<HistoryTarget | null>(null);

    /** The page's type, when it shows only its items. */
    const shownType = itemTypes.find(({ id }) => id === itemTypeId);
    const title = shownType?.plural ?? t('collection.title');

    const shownItems = items.data.flatMap((item): SelectedItem[] => {
        const itemType = types.get(item.item_type_id);
        if (!itemType) return [];
        const links = Object.entries(item.values).filter((entry): entry is [string, StoredLink[]] =>
            Array.isArray(entry[1]),
        );

        return [
            {
                id: item.id,
                item_type_id: itemType.id,
                title: nameOf(item, itemType),
                links: Object.fromEntries(links),
            },
        ];
    });
    useDeletedItems(
        items.data.map(({ id }) => id),
        () => router.reload(),
    );
    const selection = useItemSelection(itemTypeId, shownItems, items.total);
    const [bulkEditing, setBulkEditing] = useState(false);
    const [bulkDeleting, setBulkDeleting] = useState<SelectedItem[] | null>(null);
    /** What the items of the list are called, in the texts about those selected. */
    const kind = shownType ?? {
        singular: t('selection.item'),
        plural: t('selection.items'),
        gender: 'masculine' as const,
    };
    const selectedName = ({ title, item_type_id: type }: SelectedItem) =>
        title ?? untitled(types.get(type)?.singular ?? kind.singular, t);
    const selectedById = new Map(selection.items.map((item) => [item.id, item]));
    const selectedTypes = itemTypes.filter(({ id }) => selection.items.some((item) => item.item_type_id === id));
    const editable = shownType ? shownType.properties : commonProperties(selectedTypes);

    // An action refused because items are gone leaves the dialog with the others, or closes it without any.
    if (bulkEditing && (selection.items.length === 0 || editable.length === 0)) setBulkEditing(false);

    const selectButton = useRef<HTMLButtonElement>(null);
    const wasSelecting = useRef(false);
    useEffect(() => {
        // The button that ended the selection is gone.
        if (wasSelecting.current && !selection.active && document.activeElement === document.body) {
            selectButton.current?.focus({ preventScroll: true });
        }
        wasSelecting.current = selection.active;
    }, [selection.active]);

    const counted = (selected: SelectedItem[]) => countText(kind, selected.length, t);
    const selectionActions = {
        selection,
        title: t(`selection.count_${countForm(kind, selection.ids.length, t)}`, {
            items: countText(kind, selection.ids.length, t),
        }),
        nameOf: (id: string) => {
            const item = selectedById.get(id);

            return item && selectedName(item);
        },
        noProperty: editable.length === 0 ? t('selection.no_common_property') : undefined,
        onEdit: () => setBulkEditing(true),
        onDelete: () => setBulkDeleting(selection.items),
    };
    const removeSelected = (selected: SelectedItem[]) =>
        router.delete('/items/bulk', {
            data: { ids: selected.map(({ id }) => id) },
            preserveScroll: true,
            onSuccess: () => {
                rememberDeleted(selected.map(({ id }) => id));
                selection.stop();
                toast.success(
                    t(`selection.deleted_${countForm(kind, selected.length, t)}`, { items: counted(selected) }),
                );
            },
            onError: (errors) => toast.error(t.message(Object.values(errors)[0])),
        });
    const shownEntityType = links.typeOf(entity?.entity_type_id);
    const entityName = entity && links.nameOf(entity.id, entity.entity_type_id);
    const entityFilter = shownEntityType && entityName && <EntityFilter type={shownEntityType} name={entityName} />;

    // On the page of a type, or with a single type, there is nothing to choose.
    const typeToAdd = shownType ?? (itemTypes.length === 1 ? itemTypes[0] : undefined);
    const add = () => (typeToAdd ? setEditing({ type: typeToAdd }) : setChoosing(true));

    const addButton = (
        // The long name of a type wraps rather than widens the page.
        <Button onClick={add} className="h-auto min-h-9 max-w-full whitespace-normal">
            <PlusIcon />
            {shownType ? addText(shownType, t) : t('items.add')}
        </Button>
    );

    const heading = (
        <>
            <div className="flex flex-wrap items-end justify-between gap-4">
                <h1 className="min-w-0 text-2xl font-semibold break-words">{title}</h1>
                <div className="flex max-w-full flex-wrap items-center gap-2">
                    {!selection.active && (
                        <Button ref={selectButton} variant="outline" onClick={selection.start}>
                            {t('selection.start')}
                        </Button>
                    )}
                    {addButton}
                </div>
            </div>
            {entityFilter}
        </>
    );
    const properties = new Map(itemTypes.flatMap(({ properties }) => properties).map((one) => [one.id, one]));
    /** An entity of a card narrows the list to it alone. */
    const entityHref = ({ id, property }: EntityRef) => {
        const linking = properties.get(property);

        return linking && entityListHref(shownType, linking, id, sort);
    };
    const list = (
        <EntityHrefContext value={entityHref}>
            <ul className="flex flex-col gap-4">
                {items.data.map((item) => {
                    const itemType = types.get(item.item_type_id);
                    if (!itemType) return null;
                    const name = nameOf(item, itemType);

                    return (
                        <ItemCard
                            key={item.id}
                            path={`/items/${item.id}`}
                            titleValues={titleValuesOf(item, itemType)}
                            values={links.detailed(itemType.properties, item.values, itemType.layout?.fields)}
                            image={item.image && savedImage(`/items/${item.id}`, item.image)}
                            itemType={itemType}
                            hideType={!!shownType}
                            name={name}
                            selecting={
                                selection.active
                                    ? {
                                          selected: selection.ids.includes(item.id),
                                          onToggle: () => selection.toggle(item.id),
                                      }
                                    : undefined
                            }
                            onEdit={() => setEditing({ type: itemType, record: item })}
                            onCopy={() => setEditing({ type: itemType, original: item })}
                            onShowHistory={() => setHistory({ path: `/items/${item.id}`, name })}
                            onDelete={() => setDeleting({ itemType, item })}
                        />
                    );
                })}
            </ul>
            <Pagination paginator={items} preserveScroll={false} />
        </EntityHrefContext>
    );

    const remove = ({ item, itemType }: DeleteTarget) =>
        router.delete(`/items/${item.id}`, {
            preserveScroll: true,
            onSuccess: () => {
                rememberDeleted([item.id]);
                toastItem('deleted', itemType, titleValuesOf(item, itemType), t);
            },
        });

    return (
        <>
            <Head title={title} />
            {items.total === 0 && Object.keys(filters).length === 0 ? (
                <>
                    <h1 className="text-2xl font-semibold break-words">{title}</h1>
                    {entityFilter}
                    {entityName ? (
                        <NoItemOfEntity name={entityName} />
                    ) : itemTypes.length === 0 ? (
                        <EmptyState
                            icon={ShapesIcon}
                            title={t('item_types.empty_title')}
                            description={t(
                                canManageItemTypes ? 'collection.no_item_types_create' : 'collection.no_item_types_ask',
                            )}
                        >
                            {canManageItemTypes && (
                                <Button render={<Link href="/item-types" />}>
                                    <PlusIcon />
                                    {t('item_types.create_first')}
                                </Button>
                            )}
                        </EmptyState>
                    ) : (
                        <EmptyState
                            icon={LibraryIcon}
                            title={shownType ? emptyTitle(shownType, t) : t('collection.empty_title')}
                            description={t(
                                shownType
                                    ? `collection.empty_type_description_${shownType.gender}`
                                    : 'collection.empty_description',
                            )}
                        >
                            {addButton}
                        </EmptyState>
                    )}
                </>
            ) : (
                <PropertyFilteredList
                    type={shownType}
                    links={links}
                    list={shownType ? { item_type_id: shownType.id } : {}}
                    applied={filters}
                    sort={sort}
                    views={views}
                    address={entity ? { entity: entity.id } : undefined}
                    total={items.total}
                    heading={heading}
                    aside={selection.active && <SelectionBox {...selectionActions} />}
                >
                    {list}
                </PropertyFilteredList>
            )}
            {selection.active && items.total + Object.keys(filters).length > 0 && (
                <SelectionBar {...selectionActions} />
            )}
            <ItemTypePicker
                open={choosing}
                itemTypes={itemTypes}
                onOpenChange={setChoosing}
                onPick={(itemType) => {
                    setChoosing(false);
                    setEditing({ type: itemType });
                }}
            />
            <EntityLinksContext value={links}>
                <ValuesDialog
                    family="items"
                    target={editing}
                    onOpenChange={(open) => !open && setEditing(null)}
                    onSaved={() => setEditing(null)}
                    onAddNext={setEditing}
                />
                <BulkEditDialog
                    open={bulkEditing}
                    items={selection.items}
                    types={selectedTypes}
                    properties={editable}
                    mixed={!shownType}
                    kind={kind}
                    nameOf={selectedName}
                    onOpenChange={setBulkEditing}
                />
            </EntityLinksContext>
            <DeleteDialog
                target={deleting}
                title={({ item, itemType }) => t('items.delete_title', { name: nameOf(item, itemType) })}
                description={() => t('items.delete_description')}
                onOpenChange={(open) => !open && setDeleting(null)}
                onConfirm={remove}
            />
            <DeleteDialog
                target={bulkDeleting}
                title={(selected) => t('selection.delete_title', { items: counted(selected) })}
                description={(selected) => (
                    <>
                        <span className="block max-h-60 overflow-y-auto">
                            {t.boldMessage(`selection.delete_names_${selected.length === 1 ? 'one' : 'other'}`, {
                                names: t.list(selected.map(selectedName)),
                            })}
                        </span>
                        <span className="block">{t('selection.delete_final')}</span>
                    </>
                )}
                confirmLabel={(selected) => t('selection.delete_submit', { items: counted(selected) })}
                onOpenChange={(open) => !open && setBulkDeleting(null)}
                onConfirm={removeSelected}
            />
            <HistoryDialog target={history} onClose={() => setHistory(null)} />
        </>
    );
}

Collection.layout = appLayout;
