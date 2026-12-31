import { useId, useLayoutEffect, useRef, useState } from 'react';

import { Input } from '@/components/ui/input';
import { useTranslate } from '@/i18n';
import { simplify } from '@/lib/address';
import { iconNamed } from '@/lib/icons';

export interface IconOption {
    name: string;
    title: string;
}

interface Props {
    icons: readonly IconOption[];
    selected?: string;
    error?: string;
}

/** The field `icon` of a form: one icon among many, with a search. */
export function IconChoice({ icons, selected, error }: Props) {
    const t = useTranslate();
    const id = useId();
    const [chosen, setChosen] = useState(selected);
    const [search, setSearch] = useState('');
    const wanted = simplify(search.trim());
    const shown = icons.filter(({ name, title }) => simplify(title).includes(wanted) || name.includes(wanted));
    const list = useRef<HTMLDivElement>(null);
    const title = icons.find(({ name }) => name === chosen)?.title;

    // The icon of a type can be far down the list, which scrolls without the page.
    useLayoutEffect(() => {
        const current = list.current?.querySelector<HTMLElement>('label:has(:checked)');
        if (current && list.current) list.current.scrollTop = current.offsetTop - list.current.clientHeight / 2;
    }, []);

    return (
        <fieldset
            role="radiogroup"
            aria-labelledby={`${id}-label`}
            aria-invalid={error ? true : undefined}
            aria-describedby={error ? `${id}-error` : undefined}
            className="flex min-w-0 flex-col gap-1.5"
        >
            <p id={`${id}-label`} className="text-sm font-semibold">
                {t('Icon')}
            </p>
            <Input
                type="search"
                autoComplete="off"
                aria-label={t('Search for an icon')}
                placeholder={t('Search for an icon')}
                value={search}
                onChange={({ target }) => setSearch(target.value)}
                // Enter would send the form.
                onKeyDown={(event) => event.key === 'Enter' && event.preventDefault()}
            />
            {/* The search can hide the icon that is chosen, but the form still sends it. */}
            {chosen && !shown.some(({ name }) => name === chosen) && <input type="hidden" name="icon" value={chosen} />}
            {shown.length > 0 && (
                <div
                    ref={list}
                    className="relative grid max-h-64 grid-cols-[repeat(auto-fill,minmax(44px,1fr))] gap-1 overflow-y-auto rounded-md border border-input bg-card p-1.5"
                >
                    {shown.map((icon) => {
                        const Icon = iconNamed(icon.name);

                        return (
                            <label
                                key={icon.name}
                                title={icon.title}
                                className="relative flex min-h-11 cursor-pointer items-center justify-center rounded-md hover:bg-foreground/5 has-checked:bg-primary has-checked:text-primary-foreground has-focus-visible:outline-2 has-focus-visible:-outline-offset-2 has-focus-visible:outline-ring has-checked:has-focus-visible:outline-offset-1"
                            >
                                <input
                                    type="radio"
                                    name="icon"
                                    value={icon.name}
                                    checked={icon.name === chosen}
                                    onChange={() => setChosen(icon.name)}
                                    aria-label={icon.title}
                                    className="sr-only"
                                />
                                <Icon aria-hidden="true" className="size-5" />
                            </label>
                        );
                    })}
                </div>
            )}
            <p role="status" className="text-sm text-muted-foreground">
                {shown.length === 0 ? t('No icon matches this search.') : title && t('Chosen: :title', { title })}
            </p>
            {error && (
                <p id={`${id}-error`} className="text-sm text-destructive">
                    {error}
                </p>
            )}
        </fieldset>
    );
}
