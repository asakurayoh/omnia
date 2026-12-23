import { useAsyncOptions } from '@ui-sdk/react/async-options';
import { PlusIcon } from 'lucide-react';
import { type KeyboardEvent, type MouseEvent, type Ref, useRef, useState } from 'react';

import { addText } from '@/components/items/item-title';
import { Button } from '@/components/ui/button';
import {
    Combobox,
    ComboboxClear,
    ComboboxContent,
    ComboboxControl,
    ComboboxEmpty,
    ComboboxInput,
    ComboboxItem,
    ComboboxList,
    ComboboxTrigger,
} from '@/components/ui/combobox';
import { useFormLevel, ValuesDialog, type ValuesDialogTarget } from '@/components/values-dialog';
import { useLinkedEntities } from '@/hooks/use-entity-links';
import { entityName, type Heading, type LinkedEntities, titleTextProperty } from '@/lib/entity-links';
import { useTranslation } from '@/lib/i18n';
import type { Entity, EntityType } from '@/types';

type Props = {
    /** The id of the type of the entities it offers. */
    entityType: string | null | undefined;
    id: string;
    /** What it's called, when no label is linked to it. */
    label?: string;
    value: string | null;
    onChange: (value: string | null) => void;
    invalid: boolean;
    /**
     * `field` holds one entity, and may be emptied; `filter` does too, but adds none; `change` holds one of a list,
     * which only another one replaces; `add` holds none: each one chosen or added goes to a list, and the search starts
     * over.
     */
    use?: 'field' | 'filter' | 'change' | 'add';
    /** The entities it leaves out, by id. */
    except?: string[];
    inputRef?: Ref<HTMLInputElement>;
    /** Where the focus goes once an entity is added; the + button when there is nothing. */
    focusOnceAdded?: () => HTMLElement | null;
};

/** The forms open over each other from which a missing entity can still be added: that of the page, and the next. */
const deepestAdding = 2;

/** A search among the entities of a type, to choose one, and a button to add a missing one. */
export function EntityCombobox({ entityType, ...props }: Props) {
    const type = useLinkedEntities().typeOf(entityType);

    return type && <TypeCombobox type={type} {...props} />;
}

type Options = {
    entities: Entity[];
    /** Those that `entities` link to, by id, for their titles and subtitles. */
    linkedEntities: LinkedEntities;
};

/** An entity of the list, with what it shows of it. */
type Option = Entity & { heading: Heading };

async function loadOptions(type: EntityType, search: string, except: string[], signal: AbortSignal): Promise<Options> {
    const query = new URLSearchParams([['search', search], ...except.map((id) => ['except[]', id])]);
    const response = await fetch(`/entities/${type.slug}/options?${query}`, {
        headers: { Accept: 'application/json' },
        signal,
    });
    if (!response.ok) throw new Error(`The entities didn’t load: ${response.status}`);

    return response.json();
}

function TypeCombobox({
    type,
    id,
    label,
    value,
    onChange,
    invalid,
    use = 'field',
    except = [],
    inputRef,
    focusOnceAdded,
}: Omit<Props, 'entityType'> & { type: EntityType }) {
    const t = useTranslation();
    const links = useLinkedEntities();
    const options = useAsyncOptions<Option>(async (query, { signal }) => {
        const { entities, linkedEntities } = await loadOptions(type, query, except, signal);

        return entities.map((entity) => ({ ...entity, heading: links.headingOf(entity, linkedEntities) }));
    });
    // What is left out may have changed since the list loaded.
    const offered = options.status === 'error' ? [] : options.items.filter((entity) => !except.includes(entity.id));
    /** The list opens against the box rather than its input alone. */
    const [box, setBox] = useState<HTMLDivElement | null>(null);
    const [adding, setAdding] = useState<ValuesDialogTarget | null>(null);
    /** The text of a search that adds to a list, which starts over once an entity is chosen. */
    const [search, setSearch] = useState('');
    /** What was typed in the search and not chosen, which leaving the field for the + button would lose. */
    const typed = useRef('');
    const addButton = useRef<HTMLButtonElement>(null);
    /** Whether the form of a new entity closed because it was added. */
    const added = useRef(false);

    const addLabel = addText(type, t);
    const level = useFormLevel();
    const canAdd = (use === 'field' || use === 'add') && level <= deepestAdding;
    const canClear = use === 'field' || use === 'filter';
    const titleOf = ({ heading }: Option) => entityName(type, heading.title, t);

    const choose = (chosen: string | null, details: { cancel: () => void }) => {
        typed.current = '';
        // A list keeps the entity chosen: this field stays without one.
        if (use === 'add') {
            setSearch('');
            details.cancel();
        }
        // Emptied, the field gets its entity back once left.
        if (!chosen && use === 'change') details.cancel();
        if (!chosen && !canClear) return;
        const entity = offered.find((option) => option.id === chosen);
        if (entity) links.remember(entity, entity.heading.title);
        onChange(chosen);
    };

    const openForm = () => {
        const text = typed.current.trim();
        const title = titleTextProperty(type);
        added.current = false;
        setAdding({ type, startingValues: text && title ? { [title]: text } : undefined });
        typed.current = '';
    };

    return (
        <>
            <div
                className="flex min-w-0 items-start gap-2"
                onBlur={(event) => {
                    if (!event.currentTarget.contains(event.relatedTarget)) typed.current = '';
                }}
            >
                <Combobox<string>
                    value={value}
                    onValueChange={choose}
                    items={offered.map((entity) => ({ value: entity.id, label: titleOf(entity) }))}
                    itemToLabel={(entity) => links.nameOf(entity, type.id)}
                    filter={false}
                    autoHighlight
                    status={options.status}
                    {...(use === 'add' && { query: search })}
                    onQueryChange={(query, { reason }) => {
                        setSearch(reason === 'input-change' ? query : '');
                        if (reason === 'escape-key') typed.current = '';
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
                        if (change.type === 'removed') return null;
                        if (change.loading) return t('entities.loading');

                        return t(`entities.results_${change.count === 1 ? 'one' : 'other'}`, { count: change.count });
                    }}
                >
                    <ComboboxControl ref={setBox}>
                        <ComboboxInput
                            ref={inputRef}
                            id={id}
                            aria-label={label}
                            aria-invalid={invalid}
                            placeholder={use === 'add' ? `${addLabel}…` : t('entities.search')}
                            onKeyDown={(event: KeyboardEvent) => {
                                // Until the results of what was typed arrive, the list still offers those of the text
                                // before.
                                if (event.key === 'Enter' && options.status === 'loading') event.preventDefault();
                            }}
                            onClick={({ currentTarget }: MouseEvent<HTMLInputElement>) => {
                                // Typing then searches for another entity, instead of adding to the name of the one
                                // chosen.
                                if (value && currentTarget.value === links.nameOf(value, type.id)) {
                                    currentTarget.select();
                                }
                            }}
                        />
                        {canClear && <ComboboxClear aria-label={t('entities.clear')} />}
                        <ComboboxTrigger aria-label={t('entities.show_list')} />
                    </ComboboxControl>
                    <ComboboxContent anchor={box}>
                        <ComboboxEmpty>
                            {({ empty, loading, query }) => {
                                if (options.status === 'error') return t('entities.load_failed');
                                if (!empty) return null;
                                if (loading) return t('entities.loading');

                                return t(query ? 'entities.no_match' : 'entities.none');
                            }}
                        </ComboboxEmpty>
                        <ComboboxList>
                            {offered.map((entity) => {
                                const { subtitle } = entity.heading;

                                return (
                                    <ComboboxItem key={entity.id} value={entity.id} label={titleOf(entity)}>
                                        {titleOf(entity)}
                                        {subtitle && <span className="text-muted-foreground"> {subtitle}</span>}
                                    </ComboboxItem>
                                );
                            })}
                        </ComboboxList>
                    </ComboboxContent>
                </Combobox>
                {canAdd && (
                    <Button
                        ref={addButton}
                        type="button"
                        variant="outline"
                        size="icon"
                        aria-label={addLabel}
                        // Keeps the focus in the search: Safari gives none to a button, and the text typed would be
                        // gone.
                        onMouseDown={(event) => {
                            if (typed.current) event.preventDefault();
                        }}
                        onClick={openForm}
                    >
                        <PlusIcon />
                    </Button>
                )}
            </div>
            {canAdd && (
                <ValuesDialog
                    family="entities"
                    target={adding}
                    inPlace
                    finalFocus={() => (added.current && focusOnceAdded?.()) || addButton.current}
                    onOpenChange={(open) => !open && setAdding(null)}
                    onSaved={(entity) => {
                        setAdding(null);
                        if (!entity) return;
                        added.current = true;
                        links.remember(entity);
                        setSearch('');
                        onChange(entity.id);
                    }}
                />
            )}
        </>
    );
}
