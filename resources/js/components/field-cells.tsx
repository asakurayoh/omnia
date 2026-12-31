import type { ReactNode } from 'react';

import { useTranslate } from '@/i18n';

/** A type that uses a shared field. */
export interface UsedBy {
    id: string;
    name: string;
}

export const typeNames = (types: readonly UsedBy[]) => types.map(({ name }) => name).join(', ');

/**
 * The types that the page names, for its form: the server refuses a change that would reach another one, which someone
 * added meanwhile.
 */
export function NamedTypes({ types }: { types: readonly UsedBy[] }) {
    return types.map(({ id }) => <input key={id} type="hidden" name="types[]" value={id} />);
}

/** What a list tells about any field. */
export interface ListedField {
    id: string;
    name: string;
    address: string;
    /** The title of its kind. */
    kind: string;
    settings: { label: string; value: string }[];
    /** The types that use it, for a shared field in a list of shared ones. */
    types?: UsedBy[];
}

/**
 * What tells a field from the others: its name, with its address when several have the same name. Two shared fields can
 * even have the same address, so their kind and the types that use them come next.
 */
export function fieldLabel({ name, address, kind, types = [] }: ListedField, fields: readonly ListedField[]) {
    const sameName = fields.filter((field) => field.name === name);
    if (sameName.length < 2) return name;

    const sameAddress = sameName.filter((field) => field.address === address);
    const details = sameAddress.length > 1 ? [address, kind, ...types.map((itemType) => itemType.name)] : [address];

    return `${name} (${details.join(', ')})`;
}

/** The name of a field, with its address below, then anything else. */
export function FieldName({ field, children }: { field: ListedField; children?: ReactNode }) {
    return (
        <div className="max-lg:text-right">
            <span className="font-semibold">{field.name}</span>
            <span className="block text-muted-foreground">{field.address}</span>
            {children}
        </div>
    );
}

/** The kind of a field, with its settings below. */
export function FieldKindCell({ field: { kind, settings } }: { field: ListedField }) {
    const t = useTranslate();

    return (
        <div className="max-lg:text-right">
            {kind}
            {settings.length > 0 && (
                <ul className="text-muted-foreground">
                    {settings.map(({ label, value }) => (
                        <li key={label}>{t(':label: :value', { label, value })}</li>
                    ))}
                </ul>
            )}
        </div>
    );
}
