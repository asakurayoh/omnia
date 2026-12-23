import { DragDropProvider } from '@dnd-kit/react';
import { useSortable } from '@dnd-kit/react/sortable';
import { ALargeSmallIcon, PlusIcon, XIcon } from 'lucide-react';
import { type KeyboardEventHandler, useState } from 'react';

import { DragHandle } from '@/components/types/drag-handle';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { FieldError } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Toggle } from '@/components/ui/toggle';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useEscapeCancelsDrag } from '@/hooks/use-escape-cancels-drag';
import { errorsUnder } from '@/lib/field-errors';
import { useTranslation } from '@/lib/i18n';
import { maxAffix, newField } from '@/lib/item-header';
import { reorder } from '@/lib/reorder';
import { cn } from '@/lib/utils';
import type { EntityField, Property } from '@/types';

/** The columns: the grip, the name, the two affixes, the display and the cross. */
const columns = 'grid grid-cols-[1.5rem_minmax(0,1fr)_3.5rem_3.5rem_1.75rem_1.5rem] items-center gap-x-1.5';

/** What is shown of an entity: its fields in order, each with its prefix, its suffix and its display. */
export function EntityFieldsEditor({
    fields,
    choices,
    errors,
    onChange,
    onKeyDown,
}: {
    fields: EntityField[];
    /** The properties of the entity type that can be a field. */
    choices: Property[];
    /** Errors by their path under the fields, like `0.prefix`. */
    errors: Record<string, string>;
    onChange: (fields: EntityField[]) => void;
    /** On the prefixes and the suffixes, for a form around them that Enter would submit. */
    onKeyDown?: KeyboardEventHandler;
}) {
    const t = useTranslation();
    const [dragging, setDragging] = useState(false);
    useEscapeCancelsDrag(dragging);
    const available = choices.filter(({ id }) => !fields.some(({ property }) => property === id));

    return (
        <div className="flex flex-col gap-1.5">
            {fields.length === 0 ? (
                <p className="text-muted-foreground text-xs">{t('entity_fields.none')}</p>
            ) : (
                <>
                    <div aria-hidden className={cn(columns, 'text-muted-foreground text-xs')}>
                        <span className="col-start-2">{t('entity_fields.field')}</span>
                        <span>{t('header.prefix')}</span>
                        <span>{t('header.suffix')}</span>
                    </div>
                    <DragDropProvider
                        onDragStart={() => setDragging(true)}
                        onDragEnd={(event) => {
                            setDragging(false);
                            if (!event.canceled) onChange(reorder(fields, ({ property }) => property, event));
                        }}
                    >
                        <ul className="flex flex-col gap-1.5" aria-label={t('entity_fields.fields')}>
                            {fields.map((field, index) => (
                                <FieldRow
                                    key={field.property}
                                    field={field}
                                    index={index}
                                    sortable={fields.length > 1}
                                    label={choices.find(({ id }) => id === field.property)?.label ?? field.property}
                                    errors={errorsUnder(errors, String(index))}
                                    onChange={(changed) =>
                                        onChange(
                                            fields.map((existing, position) =>
                                                position === index ? changed : existing,
                                            ),
                                        )
                                    }
                                    onRemove={() => onChange(fields.filter((_, position) => position !== index))}
                                    onKeyDown={onKeyDown}
                                />
                            ))}
                        </ul>
                    </DragDropProvider>
                </>
            )}
            <DropdownMenu>
                <DropdownMenuTrigger
                    render={
                        <Button
                            type="button"
                            variant="ghost"
                            size="sm"
                            className="text-muted-foreground h-7 self-start px-2 has-[>svg]:px-2"
                            disabled={available.length === 0}
                        />
                    }
                >
                    <PlusIcon />
                    {t('entity_fields.add')}
                </DropdownMenuTrigger>
                <DropdownMenuContent align="start" className="w-60">
                    {available.map(({ id, label }) => (
                        <DropdownMenuItem key={id} onSelect={() => onChange([...fields, newField(id)])}>
                            <span className="truncate">{label}</span>
                        </DropdownMenuItem>
                    ))}
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    );
}

function FieldRow({
    field,
    index,
    sortable,
    label,
    errors,
    onChange,
    onRemove,
    onKeyDown,
}: {
    field: EntityField;
    index: number;
    sortable: boolean;
    label: string;
    errors: Record<string, string>;
    onChange: (field: EntityField) => void;
    onRemove: () => void;
    onKeyDown?: KeyboardEventHandler;
}) {
    const t = useTranslation();
    const { ref, handleRef, isDragging } = useSortable({ id: field.property, index, disabled: !sortable });
    const displayLabel = t('entity_fields.secondary', { name: label });

    return (
        <li ref={ref} className={cn('bg-popover rounded-md', isDragging && 'relative z-10 shadow-lg')}>
            <div className={columns}>
                <DragHandle ref={handleRef} disabled={!sortable} className="p-1" />
                <span title={label} className="truncate text-sm">
                    {label}
                </span>
                {(['prefix', 'suffix'] as const).map((side) => (
                    <Input
                        key={side}
                        value={field[side]}
                        maxLength={maxAffix}
                        autoComplete="off"
                        spellCheck={false}
                        aria-label={t(`entity_fields.${side}`, { name: label })}
                        aria-invalid={!!errors[side]}
                        className="h-8 px-2"
                        onKeyDown={onKeyDown}
                        onChange={(event) => onChange({ ...field, [side]: event.target.value })}
                    />
                ))}
                <Tooltip>
                    <TooltipTrigger
                        render={
                            <Toggle
                                pressed={field.secondary}
                                onPressedChange={(secondary) => onChange({ ...field, secondary })}
                                aria-label={displayLabel}
                                className="text-muted-foreground hover:text-foreground size-7 min-w-7 p-0"
                            />
                        }
                    >
                        <ALargeSmallIcon />
                    </TooltipTrigger>
                    <TooltipContent>{displayLabel}</TooltipContent>
                </Tooltip>
                <button
                    type="button"
                    aria-label={t('header.remove', { name: label })}
                    onClick={onRemove}
                    className="text-muted-foreground hover:text-foreground focus-visible:ring-ring/50 rounded-sm p-1.5 outline-none focus-visible:ring-[3px]"
                >
                    <XIcon className="size-3.5" />
                </button>
            </div>
            <FieldError className="pl-7.5">{t.message(errors.prefix ?? errors.suffix ?? errors.property)}</FieldError>
        </li>
    );
}
