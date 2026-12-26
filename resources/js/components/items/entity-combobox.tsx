import { PlusIcon } from 'lucide-react';
import { useRef, useState } from 'react';

import { addText } from '@/components/items/item-title';
import {
    RecordCombobox,
    type RecordComboboxProps,
    type RecordOption,
    useRecordSearch,
} from '@/components/items/record-combobox';
import { Button } from '@/components/ui/button';
import { useFormLevel, ValuesDialog, type ValuesDialogTarget } from '@/components/values-dialog';
import { useLinkedEntities } from '@/hooks/use-entity-links';
import { entityName, type LinkedEntities, titleTextProperty } from '@/lib/entity-links';
import { fetchJson } from '@/lib/fetch-json';
import { useTranslation } from '@/lib/i18n';
import type { Entity, EntityType } from '@/types';

type Props = RecordComboboxProps & {
    /** The id of the type of the entities it offers. */
    entityType: string | null | undefined;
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

/** An entity of the list, with its title, `null` when it's untitled. */
type Option = RecordOption & { entity: Entity; title: string | null };

function loadOptions(type: EntityType, search: string, except: string[], signal: AbortSignal): Promise<Options> {
    const query = new URLSearchParams([['search', search], ...except.map((id) => ['except[]', id])]);

    return fetchJson(`/entities/${type.slug}/options?${query}`, signal);
}

function TypeCombobox({
    type,
    focusOnceAdded,
    ...props
}: Omit<Props, 'entityType'> & {
    type: EntityType;
}) {
    const t = useTranslation();
    const links = useLinkedEntities();
    const { use = 'field', except = [], onChange } = props;
    const search = useRecordSearch();
    const [adding, setAdding] = useState<ValuesDialogTarget | null>(null);
    const addButton = useRef<HTMLButtonElement>(null);
    /** Whether the form of a new entity closed because it was added. */
    const added = useRef(false);

    const addLabel = addText(type, t);
    const level = useFormLevel();
    const canAdd = (use === 'field' || use === 'add') && level <= deepestAdding;

    const load = async (text: string, signal: AbortSignal): Promise<Option[]> => {
        const { entities, linkedEntities } = await loadOptions(type, text, except, signal);

        return entities.map((entity) => {
            const { title, subtitle } = links.headingOf(entity, linkedEntities);

            return {
                id: entity.id,
                entity,
                title,
                name: entityName(type, title, t),
                detail: subtitle && <span className="text-muted-foreground"> {subtitle}</span>,
            };
        });
    };

    const openForm = () => {
        const text = search.typed.current.trim();
        const title = titleTextProperty(type);
        added.current = false;
        setAdding({ type, startingValues: text && title ? { [title]: text } : undefined });
        search.typed.current = '';
    };

    return (
        <>
            <RecordCombobox<Option>
                {...props}
                load={load}
                nameOf={(id) => links.nameOf(id, type.id)}
                placeholder={use === 'add' ? `${addLabel}…` : t('entities.search')}
                onChoose={({ entity, title }) => links.remember(entity, title)}
                search={search}
            >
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
                            if (search.typed.current) event.preventDefault();
                        }}
                        onClick={openForm}
                    >
                        <PlusIcon />
                    </Button>
                )}
            </RecordCombobox>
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
                        search.setText('');
                        onChange(entity.id);
                    }}
                />
            )}
        </>
    );
}
