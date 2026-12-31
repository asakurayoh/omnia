import { Label } from 'radix-ui';
import { type ReactNode, useId } from 'react';

interface Control {
    id: string;
    'aria-describedby'?: string;
    'aria-invalid'?: true;
}

interface Props {
    label: string;
    help?: string;
    error?: string;
    /** Renders the control, like an `Input`, with the attributes that tie it to its label, help and error. */
    children: (control: Control) => ReactNode;
}

export function Field({ label, help, error, children }: Props) {
    const id = useId();
    const helpId = help && `${id}-help`;
    const errorId = error && `${id}-error`;

    return (
        <div className="flex flex-col gap-1.5">
            <Label.Root htmlFor={id} className="text-sm font-semibold">
                {label}
            </Label.Root>
            {children({
                id,
                'aria-describedby': [helpId, errorId].filter(Boolean).join(' ') || undefined,
                'aria-invalid': error ? true : undefined,
            })}
            {help && (
                <p id={helpId} className="text-sm text-muted-foreground">
                    {help}
                </p>
            )}
            {error && (
                <p id={errorId} className="text-sm text-destructive">
                    {error}
                </p>
            )}
        </div>
    );
}
