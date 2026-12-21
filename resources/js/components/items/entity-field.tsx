import { useAsyncOptions } from '@ui-sdk/react/async-options';
import { PlusIcon } from 'lucide-react';
import { type KeyboardEvent, type MouseEvent, useRef, useState } from 'react';

import { Button } from '@/components/ui/button';
import {
    Combobox,
    ComboboxChip,
    ComboboxChips,
    ComboboxClear,
    ComboboxContent,
    ComboboxControl,
    ComboboxEmpty,
    ComboboxInput,
    ComboboxItem,
    ComboboxList,
    ComboboxTrigger,
    ComboboxValue,
} from '@/components/ui/combobox';
import { ValuesDialog, type ValuesDialogTarget } from '@/components/values-dialog';
import { useLinkedEntities } from '@/hooks/use-entity-links';
import { entityHeading, entityName, titleTextProperty } from '@/lib/entity-links';
import { useTranslation } from '@/lib/i18n';
import { lowercaseName, nameForm } from '@/lib/text';
import type { Entity, EntityType, Property } from '@/types';

type Props = {
    property: Property;
    id: string;
    /** The ids of the entities, in the order they were added; at most one unless the property takes several. */
    value: string[];
    onChange: (value: string[]) => void;
    invalid: boolean;
};

/** The field of a property that links to entities: a select of those of its type, and a button to add a missing one. */
export function EntityField({ property, ...props }: Props) {
    const type = useLinkedEntities().typeOf(property);

    return type && <EntityCombobox property={property} type={type} {...props} />;
}

async function loadOptions(type: EntityType, search: string, signal: AbortSignal): Promise<Entity[]> {
    const response = await fetch(`/entities/${type.slug}/options?${new URLSearchParams({ search })}`, {
        headers: { Accept: 'application/json' },
        signal,
    });
    if (!response.ok) throw new Error(`The entities didn’t load: ${response.status}`);

    return response.json();
}

function EntityCombobox({ property, type, id, value, onChange, invalid }: Props & { type: EntityType }) {
    const t = useTranslation();
    const links = useLinkedEntities();
    const multiple = property.multiple ?? false;
    const options = useAsyncOptions<Entity>((query, { signal }) => loadOptions(type, query, signal));
    /** The list of a single value opens against its box rather than its input alone. */
    const [box, setBox] = useState<HTMLDivElement | null>(null);
    const [adding, setAdding] = useState<ValuesDialogTarget | null>(null);
    /** What was typed in the search and not chosen, which leaving the field for the + button would lose. */
    const typed = useRef('');

    const name = lowercaseName(type.singular.trim());
    const label = (entity: Entity) => entityName(type, entityHeading(type, entity).title, t);

    const choose = (ids: string[]) => {
        typed.current = '';
        const chosen = options.items.find((entity) => entity.id === ids.at(-1));
        if (chosen) links.remember(chosen);
        onChange(ids);
    };

    const openForm = () => {
        const text = typed.current.trim();
        const title = titleTextProperty(type);
        setAdding({ type, startingValues: text && title ? { [title]: text } : undefined });
        typed.current = '';
    };

    const input = (
        <ComboboxInput
            id={id}
            aria-invalid={invalid}
            placeholder={value.length === 0 ? t('entities.search') : undefined}
            onKeyDown={(event: KeyboardEvent) => {
                // Until the results of what was typed arrive, the list still offers those of the text before.
                if (event.key === 'Enter' && options.status === 'loading') event.preventDefault();
            }}
            onClick={({ currentTarget }: MouseEvent<HTMLInputElement>) => {
                // Typing then searches for another entity, instead of adding to the name of the one chosen.
                if (!multiple && value[0] && currentTarget.value === links.nameOf(value[0], property)) {
                    currentTarget.select();
                }
            }}
        />
    );
    const trigger = <ComboboxTrigger aria-label={t('entities.show_list')} />;

    return (
        <>
            <div
                className="flex items-start gap-2"
                onBlur={(event) => {
                    if (!event.currentTarget.contains(event.relatedTarget)) typed.current = '';
                }}
            >
                <Combobox<string, boolean>
                    multiple={multiple}
                    value={multiple ? value : (value[0] ?? null)}
                    onValueChange={(chosen) => choose(Array.isArray(chosen) ? chosen : chosen ? [chosen] : [])}
                    items={
                        options.status === 'error'
                            ? []
                            : options.items.map((entity) => ({ value: entity.id, label: label(entity) }))
                    }
                    itemToLabel={(entity) => links.nameOf(entity, property)}
                    filter={false}
                    autoHighlight
                    status={options.status}
                    onQueryChange={(query, { reason }) => {
                        if (reason === 'escape-key') typed.current = '';
                        // With several values, the list stays open once one is chosen, without the search that found it.
                        if (reason === 'item-press' && multiple) options.setQuery('');
                        if (reason !== 'input-change') return;
                        typed.current = query;
                        options.setQuery(query);
                    }}
                    onOpenChange={(open, { reason }) => {
                        // Typing opens the list on its own results; anything else, on the first entities.
                        if (!open || reason === 'input-change') return;
                        options.setQuery('');
                        options.reload();
                    }}
                    announcement={(change) => {
                        if (change.type === 'removed') return t('entities.removed', { name: change.label });
                        if (change.loading) return t('entities.loading');

                        return t(`entities.results_${change.count === 1 ? 'one' : 'other'}`, { count: change.count });
                    }}
                >
                    {multiple ? (
                        <ComboboxChips className="items-start">
                            <div className="flex min-w-0 flex-1 flex-wrap items-center gap-1.5">
                                <ComboboxValue>
                                    {() =>
                                        value.map((entity) => (
                                            <ComboboxChip
                                                key={entity}
                                                value={entity}
                                                removeLabel={t('entities.remove', {
                                                    name: links.nameOf(entity, property),
                                                })}
                                            >
                                                {links.nameOf(entity, property)}
                                            </ComboboxChip>
                                        ))
                                    }
                                </ComboboxValue>
                                {input}
                            </div>
                            {trigger}
                        </ComboboxChips>
                    ) : (
                        <ComboboxControl ref={setBox}>
                            {input}
                            <ComboboxClear aria-label={t('entities.clear')} />
                            {trigger}
                        </ComboboxControl>
                    )}
                    <ComboboxContent anchor={multiple ? undefined : box}>
                        <ComboboxEmpty>
                            {({ empty, loading, query }) => {
                                if (options.status === 'error') return t('entities.load_failed');
                                if (!empty) return null;
                                if (loading) return t('entities.loading');

                                return t(query ? 'entities.no_match' : 'entities.none');
                            }}
                        </ComboboxEmpty>
                        <ComboboxList>
                            {options.status !== 'error' &&
                                options.items.map((entity) => {
                                    const { subtitle } = entityHeading(type, entity);

                                    return (
                                        <ComboboxItem key={entity.id} value={entity.id} label={label(entity)}>
                                            {label(entity)}
                                            {subtitle && <span className="text-muted-foreground"> {subtitle}</span>}
                                        </ComboboxItem>
                                    );
                                })}
                        </ComboboxList>
                    </ComboboxContent>
                </Combobox>
                <Button
                    type="button"
                    variant="outline"
                    size="icon"
                    aria-label={t(`entities.add_${nameForm(name, type.gender, t.locale)}`, { name })}
                    // Keeps the focus in the search: Safari gives none to a button, and the text typed would be gone.
                    onMouseDown={(event) => {
                        if (typed.current) event.preventDefault();
                    }}
                    onClick={openForm}
                >
                    <PlusIcon />
                </Button>
            </div>
            <ValuesDialog
                family="entities"
                target={adding}
                inPlace
                onOpenChange={(open) => !open && setAdding(null)}
                onSaved={(entity) => {
                    setAdding(null);
                    if (!entity) return;
                    links.remember(entity);
                    onChange(multiple ? [...value, entity.id] : [entity.id]);
                }}
            />
        </>
    );
}
