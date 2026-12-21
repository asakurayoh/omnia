import { Form as InertiaForm } from '@inertiajs/react';
import { type ComponentProps, type ComponentRef, useRef } from 'react';

type FormProps = Omit<ComponentProps<typeof InertiaForm<Record<string, unknown>>>, 'ref'>;

/**
 * Inertia's `<Form>`, whose fields lose their error as soon as they change, and only those: an error is keyed by the
 * `name` of its input. Every page uses it rather than Inertia's.
 */
export function Form({ onChange, ...props }: FormProps) {
    const form = useRef<ComponentRef<typeof InertiaForm<Record<string, unknown>>>>(null);

    return (
        <InertiaForm
            ref={form}
            onChange={(event) => {
                const name = (event.target as Element).getAttribute('name');
                if (name && form.current?.errors[name]) form.current.clearErrors(name);
                onChange?.(event);
            }}
            {...props}
        />
    );
}
