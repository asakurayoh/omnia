import { type ReactNode, useState } from 'react';

type Errors = Record<string, string>;

interface State {
    errors: Errors;
    processing: boolean;
    clearErrors: (...names: string[]) => void;
}

interface Props {
    action: string;
    method: string;
    onSuccess?: () => void;
    children: (state: State) => ReactNode;
}

/** Inertia's `Form`, showing the errors that the server would answer with. */
export function formWithErrors(errors: Errors) {
    return ({ action, method, children }: Props) => (
        <form action={action} method={method}>
            {children({ errors, processing: false, clearErrors: () => undefined })}
        </form>
    );
}

/** Inertia's `Form`, whose answer depends on its address. It keeps its errors until it is sent again, or created again. */
export function formWithAnswers(answers: Record<string, Errors>) {
    return ({ action, method, onSuccess, children }: Props) => {
        const [errors, setErrors] = useState<Errors>({});

        return (
            <form
                action={action}
                method={method}
                onSubmit={(event) => {
                    event.preventDefault();
                    setErrors(answers[action] ?? {});
                    if (!answers[action]) onSuccess?.();
                }}
            >
                {children({
                    errors,
                    processing: false,
                    clearErrors: (...names) =>
                        setErrors(Object.fromEntries(Object.entries(errors).filter(([name]) => !names.includes(name)))),
                })}
            </form>
        );
    };
}
