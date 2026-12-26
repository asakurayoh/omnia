import { useAsyncOptions } from '@ui-sdk/react/async-options';
import {
    type KeyboardEvent,
    type MouseEvent,
    type ReactNode,
    type Ref,
    type RefObject,
    useId,
    useRef,
    useState,
} from 'react';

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
import { useTranslation } from '@/lib/i18n';
import { describedByAll } from '@/lib/utils';

export type RecordComboboxProps = {
    id: string;
    /** What it's called, when no label is linked to it. */
    label?: string;
    value: string | null;
    onChange: (value: string | null) => void;
    /** Said to screen readers only: its label shows it. */
    required?: boolean;
    invalid: boolean;
    /** The id of a message about it elsewhere in the form. */
    describedBy?: string;
    /**
     * `field` holds one record, and may be emptied; `filter` does too, but adds none; `change` holds one of a list,
     * which only another one replaces; `add` holds none: each one chosen or added goes to a list, and the search starts
     * over.
     */
    use?: 'field' | 'filter' | 'change' | 'add';
    /** The records it leaves out, by id. */
    except?: string[];
    inputRef?: Ref<HTMLInputElement>;
};

/** A record of the list: its name, and what tells it from another one of the same name, after it in muted text. */
export type RecordOption = { id: string; name: string; detail?: ReactNode };

/** The text of a search, which what adds a record beside it reads and starts over. */
export type RecordSearch = {
    /** The text of a search that adds to a list. */
    text: string;
    setText: (text: string) => void;
    /** What was typed in the search and not chosen, which leaving the field would lose. */
    typed: RefObject<string>;
};

export function useRecordSearch(): RecordSearch {
    const [text, setText] = useState('');
    const typed = useRef('');

    return { text, setText, typed };
}

/** A search on the server among the entities of a type, or the items of the user, to choose one. */
export function RecordCombobox<Option extends RecordOption>({
    id,
    label,
    value,
    onChange,
    required,
    invalid,
    describedBy,
    use = 'field',
    except = [],
    inputRef,
    load,
    nameOf,
    detail,
    placeholder,
    onChoose,
    search,
    children,
}: RecordComboboxProps & {
    /** The first records that match a text, or the first of all without one. */
    load: (search: string, signal: AbortSignal) => Promise<Option[]>;
    /** The name of the one chosen. */
    nameOf: (id: string) => string;
    /** What follows it in the field, small and muted. */
    detail?: string;
    placeholder: string;
    /** Before `onChange`, with the record itself. */
    onChoose: (option: Option) => void;
    search: RecordSearch;
    /** At the right of the field. */
    children?: ReactNode;
}) {
    const t = useTranslation();
    const detailId = useId();
    const options = useAsyncOptions<Option>((query, { signal }) => load(query, signal));
    // What is left out may have changed since the list loaded.
    const offered = options.status === 'error' ? [] : options.items.filter((option) => !except.includes(option.id));
    /** The list opens against the box rather than its input alone. */
    const [box, setBox] = useState<HTMLDivElement | null>(null);
    /** Whether the input has a text typed in place of the name of the one chosen. */
    const [isTyping, setIsTyping] = useState(false);
    const canClear = use === 'field' || use === 'filter';
    const { typed } = search;

    const choose = (chosen: string | null, details: { cancel: () => void }) => {
        typed.current = '';
        setIsTyping(false);
        // A list keeps the record chosen: this field stays without one.
        if (use === 'add') {
            search.setText('');
            details.cancel();
        }
        // Emptied, the field gets its record back once left.
        if (!chosen && use === 'change') details.cancel();
        if (!chosen && !canClear) return;
        const option = offered.find((option) => option.id === chosen);
        if (option) onChoose(option);
        onChange(chosen);
    };

    return (
        <div
            className="flex min-w-0 items-start gap-2"
            onBlur={(event) => {
                if (!event.currentTarget.contains(event.relatedTarget)) typed.current = '';
            }}
        >
            <Combobox<string>
                value={value}
                onValueChange={choose}
                items={offered.map((option) => ({ value: option.id, label: option.name }))}
                itemToLabel={nameOf}
                filter={false}
                autoHighlight
                status={options.status}
                {...(use === 'add' && { query: search.text })}
                onQueryChange={(query, { reason }) => {
                    search.setText(reason === 'input-change' ? query : '');
                    setIsTyping(reason === 'input-change');
                    if (reason === 'escape-key') typed.current = '';
                    if (reason !== 'input-change') return;
                    typed.current = query;
                    options.setQuery(query);
                }}
                onOpenChange={(open, { reason }) => {
                    // Closed without a choice, the field has its name again.
                    if (!open) setIsTyping(false);
                    // Typing opens the list on its own results; anything else, on the first records.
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
                    <div className="relative flex min-w-0 flex-1">
                        <ComboboxInput
                            ref={inputRef}
                            id={id}
                            aria-label={label}
                            aria-required={required}
                            aria-invalid={invalid}
                            aria-describedby={describedByAll(value && detail && detailId, describedBy)}
                            placeholder={placeholder}
                            onKeyDown={(event: KeyboardEvent) => {
                                // Until the results of what was typed arrive, the list still offers those of the text
                                // before.
                                if (event.key === 'Enter' && options.status === 'loading') event.preventDefault();
                            }}
                            onClick={({ currentTarget }: MouseEvent<HTMLInputElement>) => {
                                // Typing then searches for another record, instead of adding to the name of the one
                                // chosen.
                                if (value && currentTarget.value === nameOf(value)) currentTarget.select();
                            }}
                        />
                        {value && detail && !isTyping && (
                            // An input has a single style: the detail is over it, after a hidden copy of its text.
                            <span className="pointer-events-none absolute inset-0 flex items-baseline">
                                <span aria-hidden className="invisible truncate whitespace-pre">
                                    {nameOf(value)}
                                </span>
                                <span id={detailId} className="text-muted-foreground shrink-0 text-[0.85em]">
                                    &nbsp;{detail}
                                </span>
                            </span>
                        )}
                    </div>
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
                        {offered.map((option) => (
                            <ComboboxItem key={option.id} value={option.id} label={option.name}>
                                {option.name}
                                {option.detail}
                            </ComboboxItem>
                        ))}
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
            {children}
        </div>
    );
}
