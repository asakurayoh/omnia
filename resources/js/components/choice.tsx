import { useId } from 'react';

interface Option<Value extends string> {
    value: Value;
    label: string;
    help?: string;
    lang?: string;
}

interface Props<Value extends string> {
    name: string;
    label: string;
    options: readonly Option<Value>[];
    selected?: Value;
    error?: string;
    onChange?: (value: Value) => void;
}

/** A field with one answer among a few. Options with a help text are one below the other. */
export function Choice<Value extends string>({ name, label, options, selected, error, onChange }: Props<Value>) {
    const errorId = useId();
    const stacked = options.some((option) => option.help);

    return (
        <fieldset
            role="radiogroup"
            aria-invalid={error ? true : undefined}
            aria-describedby={error ? errorId : undefined}
        >
            <legend className="text-sm font-semibold">{label}</legend>
            <div className={stacked ? 'flex flex-col gap-1.5 pt-1' : 'flex flex-wrap gap-x-6'}>
                {options.map(({ value, label, help, lang }) => (
                    <label
                        key={value}
                        lang={lang}
                        className="flex min-h-11 cursor-pointer items-center gap-2 lg:min-h-9"
                    >
                        <input
                            type="radio"
                            name={name}
                            value={value}
                            defaultChecked={value === selected}
                            onChange={() => onChange?.(value)}
                            className="size-4 shrink-0 accent-primary"
                        />
                        <span>
                            {label}
                            {help && <span className="block text-sm text-muted-foreground">{help}</span>}
                        </span>
                    </label>
                ))}
            </div>
            {error && (
                <p id={errorId} className="text-sm text-destructive">
                    {error}
                </p>
            )}
        </fieldset>
    );
}
