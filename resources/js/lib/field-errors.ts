/**
 * A form's errors are keyed by the path of their field in its data, like `values.<id>`, `properties.2.slug` or
 * `header.templates.0.title`. A field's error clears as soon as the field changes; see the Errors rule in
 * `docs/design.md`.
 */

/** The value at a dotted path, like `header.templates.0.title`, or `undefined` when there is none. */
export function valueAt(data: unknown, path: string): unknown {
    return path.split('.').reduce<unknown>((value, key) => {
        if (typeof value !== 'object' || value === null) return undefined;

        return (value as Record<string, unknown>)[key];
    }, data);
}

/** Whether two values of a form are the same, however deep. */
export function same(a: unknown, b: unknown): boolean {
    if (Object.is(a, b)) return true;
    if (typeof a !== 'object' || typeof b !== 'object' || a === null || b === null) return false;
    if (Array.isArray(a) !== Array.isArray(b)) return false;

    const keys = Object.keys(a);
    if (keys.length !== Object.keys(b).length) return false;

    return keys.every(
        (key) => key in b && same((a as Record<string, unknown>)[key], (b as Record<string, unknown>)[key]),
    );
}

/**
 * The fields, among `fields`, whose value differs between `before` and `after`. A list changes with any of its
 * entries, and an entry that moved changes too: its path now leads to another one.
 */
export function changedFields(fields: string[], before: unknown, after: unknown): string[] {
    return fields.filter((field) => !same(valueAt(before, field), valueAt(after, field)));
}

/** The fields at `path` or under it, for a list that shows the errors of its entries with its own. */
export function fieldsUnder(fields: string[], path: string): string[] {
    return fields.filter((field) => field === path || field.startsWith(`${path}.`));
}

/** Clears the errors at `path` or under it, for a list that shows those of its entries, once it has changed. */
export function clearErrorsUnder<E extends object>(
    form: { errors: E; clearErrors: (...fields: (keyof E & string)[]) => void },
    path: string,
) {
    const fields = fieldsUnder(Object.keys(form.errors), path) as (keyof E & string)[];
    // With no field, Inertia's `clearErrors` would clear every error of the form.
    if (fields.length > 0) form.clearErrors(...fields);
}

/** The errors under `path`, by the rest of their own path. */
export function errorsUnder(errors: Record<string, string>, path: string): Record<string, string> {
    return Object.fromEntries(
        fieldsUnder(Object.keys(errors), path).map((field) => [field.slice(path.length + 1), errors[field]]),
    );
}
