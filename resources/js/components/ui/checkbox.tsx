import { type ComponentProps, useId } from 'react';

interface Props extends Omit<ComponentProps<'input'>, 'type'> {
    label: string;
    help?: string;
}

/** A box to check, with its label. A form sends nothing for a box that isn't checked. */
export function Checkbox({ label, help, ...props }: Props) {
    const id = useId();

    return (
        <div>
            <label className="flex min-h-11 cursor-pointer items-center gap-2 lg:min-h-9">
                <input
                    type="checkbox"
                    aria-describedby={help && `${id}-help`}
                    className="size-4 shrink-0 accent-primary"
                    {...props}
                />
                {label}
            </label>
            {help && (
                <p id={`${id}-help`} className="pl-6 text-sm text-muted-foreground">
                    {help}
                </p>
            )}
        </div>
    );
}
