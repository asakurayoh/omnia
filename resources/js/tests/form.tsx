import type { ReactNode } from 'react';

interface Props {
    action: string;
    method: string;
    children: (state: { errors: Record<string, string>; processing: boolean }) => ReactNode;
}

/** Inertia's `Form`, showing the errors that the server would answer with. */
export function formWithErrors(errors: Record<string, string>) {
    return ({ action, method, children }: Props) => (
        <form action={action} method={method}>
            {children({ errors, processing: false })}
        </form>
    );
}
