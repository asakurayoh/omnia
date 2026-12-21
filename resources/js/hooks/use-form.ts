import { useForm as useInertiaForm, useHttp } from '@inertiajs/react';
import { useLayoutEffect, useRef } from 'react';

import { changedFields } from '@/lib/field-errors';

/**
 * Clears the error of each field whose value changes, and only those: the others stay until they change too, or until
 * the next submit. `errors` are keyed by the path of their field in `data`. Runs before the browser paints, so a
 * changed field never shows its old error.
 */
export function useClearChangedErrors(
    data: unknown,
    errors: Partial<Record<string, unknown>>,
    clear: (fields: string[]) => void,
) {
    const previous = useRef(data);

    useLayoutEffect(() => {
        const before = previous.current;
        previous.current = data;
        if (before === data) return;

        const shown = Object.keys(errors).filter((field) => errors[field]);
        const changed = changedFields(shown, before, data);
        if (changed.length > 0) clear(changed);
    });
}

/** Inertia's `useForm`, whose fields lose their error as soon as they change. Every form uses it rather than Inertia's. */
export const useForm = ((...args: Parameters<typeof useInertiaForm>) => {
    const form = useInertiaForm(...args);
    useClearChangedErrors(form.data, form.errors, (fields) =>
        form.clearErrors(...(fields as (keyof typeof form.errors)[])),
    );

    return form;
}) as typeof useInertiaForm;

/**
 * `useForm` for a form sent without leaving the page nor reloading it: the server answers in JSON, which `onSuccess`
 * receives.
 */
export const useJsonForm = ((...args: Parameters<typeof useHttp>) => {
    const form = useHttp(...args);
    useClearChangedErrors(form.data, form.errors, (fields) =>
        form.clearErrors(...(fields as (keyof typeof form.errors)[])),
    );

    return form;
}) as typeof useHttp;
