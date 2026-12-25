import { XIcon } from 'lucide-react';
import { useLayoutEffect, useRef } from 'react';

import { EntityCombobox } from '@/components/items/entity-combobox';
import { ItemCombobox } from '@/components/items/item-combobox';
import { PropertyControl } from '@/components/items/property-control';
import type { RecordComboboxProps } from '@/components/items/record-combobox';
import { isRefused, ValueError, type ValueProblem } from '@/components/items/value-error';
import { RequiredMark } from '@/components/required-mark';
import { Button } from '@/components/ui/button';
import { useLinkedEntities } from '@/hooks/use-entity-links';
import { useTranslation } from '@/lib/i18n';
import { linkedItemName } from '@/lib/item-links';
import { type LinkDraft, linkInputName } from '@/lib/item-values';
import { startsWithVowel } from '@/lib/text';
import { cn } from '@/lib/utils';
import type { LinkValue, Property } from '@/types';

type Props = {
    property: Property;
    /** The id of the search that adds a row. */
    id: string;
    rows: LinkDraft[];
    onChange: (rows: LinkDraft[]) => void;
    /** Whether it needs one for now, which a rule can ask. */
    required: boolean;
    /** The id of a message about it elsewhere in the form. */
    describedBy?: string;
    /** The error of the whole field. */
    invalid: boolean;
    /** What is wrong with a row. */
    problemOf: (row: LinkDraft, position: number) => ValueProblem | undefined;
    /** Called on every edit of a row's value, even one that leaves it as it was. */
    onEdit: (row: number) => void;
};

/**
 * The field of a property that takes several entities, or several items: a search that adds one, then a row for each,
 * with the value that the property associates with an entity, if any. On a phone, the value is under its entity.
 */
export function EntityRows({ property, id, rows, onChange, required, describedBy, invalid, problemOf, onEdit }: Props) {
    const t = useTranslation();
    const links = useLinkedEntities();
    const search = useRef<HTMLInputElement>(null);
    /** The row just added, whose value takes the focus. */
    const added = useRef<string | null>(null);
    const linkValue = property.link_value;
    const type = links.typeOf(property.entity_type_id);
    const isItem = property.kind === 'item';
    const valueId = (key: string) => `${id}-${key}-value`;

    /** The field that takes the focus once a row is added: its value or, without one, the search again. */
    const nextField = (): HTMLElement | null => {
        if (!added.current) return null;
        if (!linkValue) return search.current;
        const field = document.getElementById(valueId(added.current));

        // A yes/no is several buttons, whose chosen one, or the first, takes the focus.
        return field?.matches('input, button')
            ? field
            : (field?.querySelector<HTMLElement>('[tabindex="0"], button, input') ?? null);
    };
    useLayoutEffect(() => {
        nextField()?.focus();
    }, [rows.length]);

    const add = (entity: string) => {
        added.current = crypto.randomUUID();
        onChange([...rows, { key: added.current, entity, value: null }]);
    };
    const change = (key: string, changes: Partial<LinkDraft>) =>
        onChange(rows.map((row) => (row.key === key ? { ...row, ...changes } : row)));
    const remove = (key: string) => {
        added.current = null;
        search.current?.focus();
        onChange(rows.filter((row) => row.key !== key));
    };

    // Without a value, nothing would tell two rows of the same entity apart.
    const others = (key?: string) =>
        linkValue ? undefined : rows.filter((row) => row.key !== key).map((row) => row.entity);

    const columns =
        linkValue && '@sm/entity-rows:grid @sm/entity-rows:grid-cols-[minmax(0,1fr)_minmax(0,1fr)_--spacing(9)]';

    const adding: RecordComboboxProps = {
        id,
        use: 'add',
        value: null,
        onChange: (entity) => entity && add(entity),
        except: others(),
        required,
        invalid,
        describedBy,
        inputRef: search,
    };

    return (
        <div className="@container/entity-rows flex min-w-0 flex-col gap-2">
            {isItem ? (
                <ItemCombobox property={property} {...adding} />
            ) : (
                <EntityCombobox entityType={property.entity_type_id} focusOnceAdded={nextField} {...adding} />
            )}
            {linkValue && rows.length > 0 && (
                <div
                    aria-hidden
                    className={cn('text-muted-foreground hidden gap-x-2 text-xs @sm/entity-rows:-mb-1', columns)}
                >
                    <span className="truncate">{type?.singular}</span>
                    <LinkValueLabel value={linkValue} />
                </div>
            )}
            {rows.length > 0 && (
                <ul className="flex flex-col gap-2">
                    {rows.map((row, index) => {
                        const { key, entity, value } = row;
                        const name = isItem
                            ? linkedItemName(links.itemOf(entity), t)
                            : links.nameOf(entity, property.entity_type_id);
                        const problem = problemOf(row, index);
                        const changing: RecordComboboxProps = {
                            id: `${id}-${key}`,
                            label: isItem ? property.label : type?.singular,
                            use: 'change',
                            value: entity,
                            onChange: (chosen) => chosen && change(key, { entity: chosen }),
                            except: others(key),
                            invalid: isRefused(problem) && !linkValue,
                        };

                        return (
                            <li
                                key={key}
                                className={cn(
                                    'flex flex-col gap-2',
                                    linkValue && 'border-t pt-2.5 @sm/entity-rows:border-t-0 @sm/entity-rows:pt-0',
                                )}
                            >
                                <div className={cn('grid grid-cols-[minmax(0,1fr)_--spacing(9)] gap-2', columns)}>
                                    {isItem ? (
                                        <ItemCombobox property={property} {...changing} />
                                    ) : (
                                        <EntityCombobox entityType={property.entity_type_id} {...changing} />
                                    )}
                                    {linkValue && (
                                        <div className="col-start-1 row-start-2 flex min-w-0 flex-col gap-1 @sm/entity-rows:col-start-2 @sm/entity-rows:row-start-1">
                                            <div
                                                aria-hidden
                                                className="text-muted-foreground text-xs @sm/entity-rows:hidden"
                                            >
                                                <LinkValueLabel value={linkValue} />
                                            </div>
                                            <PropertyControl
                                                property={linkValue}
                                                id={valueId(key)}
                                                name={linkInputName(property.id, index)}
                                                label={t(
                                                    startsWithVowel(name, t.locale)
                                                        ? 'entities.value_of_vowel'
                                                        : 'entities.value_of',
                                                    { label: linkValue.label, name },
                                                )}
                                                value={value}
                                                onChange={(changed) => change(key, { value: changed })}
                                                onEdit={() => onEdit(index)}
                                                invalid={isRefused(problem)}
                                                align="end"
                                            />
                                        </div>
                                    )}
                                    <Button
                                        type="button"
                                        variant="ghost"
                                        size="icon"
                                        aria-label={t('entities.remove', { name })}
                                        onClick={() => remove(key)}
                                        className={cn(
                                            'text-muted-foreground hover:text-foreground col-start-2 row-start-1',
                                            linkValue && '@sm/entity-rows:col-start-3',
                                        )}
                                    >
                                        <XIcon />
                                    </Button>
                                </div>
                                <ValueError problem={problem} id={valueId(key)} />
                            </li>
                        );
                    })}
                </ul>
            )}
        </div>
    );
}

/** What the values of the rows are called. */
function LinkValueLabel({ value }: { value: LinkValue }) {
    return (
        <span className="flex min-w-0 gap-0.5">
            <span className="truncate">{value.label}</span>
            {value.required && <RequiredMark className="text-xs leading-[inherit] font-normal" />}
        </span>
    );
}
